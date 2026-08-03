//! Differential testing harness comparing Rust port against compiled C reference.

use proptest::prelude::*;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

static C_BUILD: OnceLock<PathBuf> = OnceLock::new();

/// Compiles reference/tinyexpr.c into target/c_interp.exe (or target/c_interp) once.
fn ensure_c_reference_binary() -> &'static PathBuf {
    C_BUILD.get_or_init(|| {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let target_dir = manifest_dir.join("target");
        if !target_dir.exists() {
            std::fs::create_dir_all(&target_dir).expect("Failed to create target directory");
        }

        let exe_name = if cfg!(windows) {
            "c_interp.exe"
        } else {
            "c_interp"
        };
        let binary_path = target_dir.join(exe_name);

        let runner_c_path = target_dir.join("c_interp_runner.c");
        let runner_c_code = r#"
#include <stdio.h>
#include <stdlib.h>
#include "tinyexpr.h"

int main(int argc, char *argv[]) {
    if (argc < 2) {
        fprintf(stderr, "Usage: %s <expression>\n", argv[0]);
        return 1;
    }
    int err = 0;
    double val = te_interp(argv[1], &err);
    printf("%.17g\n%d\n", val, err);
    return 0;
}
"#;
        std::fs::write(&runner_c_path, runner_c_code).expect("Failed to write c_interp_runner.c");

        let tinyexpr_c = manifest_dir.join("reference").join("tinyexpr.c");
        let reference_dir = manifest_dir.join("reference");

        let gcc_cmd = "gcc";
        let mut command = Command::new(gcc_cmd);
        command
            .arg("-O2")
            .arg(&tinyexpr_c)
            .arg(&runner_c_path)
            .arg("-I")
            .arg(&reference_dir)
            .arg("-o")
            .arg(&binary_path);

        if cfg!(windows) {
            if let Ok(path) = std::env::var("PATH") {
                let msys_path = r"C:\msys64\ucrt64\bin";
                let new_path = format!("{};{}", msys_path, path);
                command.env("PATH", new_path);
            }
        }

        let output = command.output();
        let compile_success = match output {
            Ok(ref out) => out.status.success(),
            Err(_) => false,
        };

        if !compile_success {
            if cfg!(windows) {
                let fallback_gcc = r"C:\msys64\ucrt64\bin\gcc.exe";
                let mut fallback_cmd = Command::new(fallback_gcc);
                fallback_cmd
                    .arg("-O2")
                    .arg(&tinyexpr_c)
                    .arg(&runner_c_path)
                    .arg("-I")
                    .arg(&reference_dir)
                    .arg("-o")
                    .arg(&binary_path);

                let fallback_out = fallback_cmd
                    .output()
                    .expect("Failed to execute gcc fallback at C:\\msys64\\ucrt64\\bin\\gcc.exe");

                assert!(
                    fallback_out.status.success(),
                    "gcc compilation failed:\nstdout: {}\nstderr: {}",
                    String::from_utf8_lossy(&fallback_out.stdout),
                    String::from_utf8_lossy(&fallback_out.stderr)
                );
            } else {
                let out = output.expect("Failed to run gcc command");
                panic!(
                    "gcc compilation failed:\nstdout: {}\nstderr: {}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                );
            }
        }

        assert!(
            binary_path.exists(),
            "Compiled C binary not found at {:?}",
            binary_path
        );
        binary_path
    })
}

/// Evaluates expression string using compiled C reference executable.
/// Returns (result: f64, error_code: i32).
pub fn eval_c_reference(expr: &str) -> (f64, i32) {
    let binary_path = ensure_c_reference_binary();
    let output = Command::new(binary_path)
        .arg(expr)
        .output()
        .expect("Failed to execute c_interp binary");

    assert!(
        output.status.success(),
        "c_interp binary execution failed for expression '{}': {}",
        expr,
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout_str = String::from_utf8_lossy(&output.stdout);
    let mut lines = stdout_str.lines();

    let val_str = lines
        .next()
        .expect("Missing value line from C binary output")
        .trim();
    let err_str = lines
        .next()
        .expect("Missing error line from C binary output")
        .trim();

    let val: f64 = match val_str.parse() {
        Ok(v) => v,
        Err(_) => {
            let lower = val_str.to_lowercase();
            if lower.contains("nan") || lower.contains("ind") {
                f64::NAN
            } else if lower.contains("-inf") {
                f64::NEG_INFINITY
            } else if lower.contains("inf") {
                f64::INFINITY
            } else {
                panic!("Failed to parse f64 from C output string: '{}'", val_str);
            }
        }
    };

    let err: i32 = err_str.parse().unwrap_or_else(|_| {
        panic!(
            "Failed to parse error code i32 from C output string: '{}'",
            err_str
        )
    });

    (val, err)
}

/// Helper assertion function comparing Rust `interp()` against `eval_c_reference()`.
fn assert_differential(expr: &str) {
    let mut rust_err = -1;
    let rust_res = tinyexpr_rs::interp(expr, Some(&mut rust_err));
    let (c_res, c_err) = eval_c_reference(expr);

    assert_eq!(
        rust_err, c_err,
        "Error position mismatch for expression '{expr}': Rust={rust_err}, C={c_err}"
    );

    if c_err != 0 {
        assert!(
            rust_res.is_nan(),
            "Rust result should be NaN on error for '{expr}', got {rust_res}"
        );
        assert!(
            c_res.is_nan(),
            "C result should be NaN on error for '{expr}', got {c_res}"
        );
    } else {
        assert_close(rust_res, c_res, expr);
    }
}

/// Helper function comparing two f64 values for floating-point equivalence.
fn assert_close(rust_res: f64, c_res: f64, expr: &str) {
    if rust_res.is_nan() && c_res.is_nan() {
        return;
    }
    if rust_res.is_infinite() || c_res.is_infinite() {
        assert_eq!(
            rust_res.is_infinite(),
            c_res.is_infinite(),
            "Infinity status mismatch for '{expr}': Rust={rust_res}, C={c_res}"
        );
        assert_eq!(
            rust_res.is_sign_positive(),
            c_res.is_sign_positive(),
            "Infinity sign mismatch for '{expr}': Rust={rust_res}, C={c_res}"
        );
        return;
    }

    let diff = (rust_res - c_res).abs();
    if diff <= 1e-10 {
        return;
    }

    let rel_diff = if c_res.abs() > 1e-9 {
        diff / c_res.abs()
    } else {
        diff
    };

    assert!(
        rel_diff <= 1e-10,
        "Numeric value mismatch for '{expr}': Rust={rust_res}, C={c_res} (abs_diff={diff}, rel_diff={rel_diff})"
    );
}

// ---------------------------------------------------------------------------
// 1. Adversarial Hand-picked Test Cases
// ---------------------------------------------------------------------------

#[test]
fn test_division_by_zero() {
    let cases = ["1/0", "0/0", "-5/0", "(1+2)/(3-3)", "10 / 0.0"];
    for expr in cases {
        assert_differential(expr);
    }
}

#[test]
fn test_sqrt_log_edge_cases() {
    let cases = [
        "sqrt(-1)",
        "sqrt(-100)",
        "ln(0)",
        "ln(-1)",
        "log10(-5)",
        "log10(0)",
        "log(0)",
        "log(-2)",
    ];
    for expr in cases {
        assert_differential(expr);
    }
}

#[test]
fn test_huge_exponents() {
    let cases = ["10^300", "2^1024", "10^500", "(2^50)^20"];
    for expr in cases {
        assert_differential(expr);
    }
}

#[test]
fn test_deeply_nested_parens() {
    let cases = [
        "(((((((1+2)))))))",
        "((((((((((((((((((((1+2)*3)-4)/5)+6)-7)*8)+9)-10))))))))))))))))))",
        "((((((((((5))))))))))",
    ];
    for expr in cases {
        assert_differential(expr);
    }
}

#[test]
fn test_hex_literals_and_scientific_notation() {
    let cases = [
        "0x10", "0x1.8p3", "1e3", "1.0e-5", "0x0", "0xFF", "0x1p4", "2.5e-3", "1.234e+5",
    ];
    for expr in cases {
        assert_differential(expr);
    }
}

#[test]
fn test_whitespace_variance() {
    let cases = [
        " 1   +   2 ",
        "\t\n1\r+2",
        "   \n\t  sin(  pi  /  2  )  \r\n ",
        "  12.5   *   4.0  ",
        "\r\n\t 100 \r\n",
    ];
    for expr in cases {
        assert_differential(expr);
    }
}

#[test]
fn test_all_builtin_functions() {
    let cases = [
        "abs(-42.5)",
        "acos(-0.5)",
        "asin(0.5)",
        "atan(1.0)",
        "atan2(3.0, 4.0)",
        "ceil(4.2)",
        "cos(pi)",
        "cosh(1.5)",
        "e",
        "e()",
        "exp(2.0)",
        "fac(6)",
        "floor(4.8)",
        "ln(e)",
        "log(1000)",
        "log10(100)",
        "ncr(10, 4)",
        "npr(8, 3)",
        "pi",
        "pi()",
        "pow(3, 4)",
        "sin(pi/6)",
        "sinh(1.2)",
        "sqrt(144)",
        "tan(pi/4)",
        "tanh(0.8)",
    ];

    for expr in cases {
        assert_differential(expr);
    }
}

#[test]
fn test_error_path_parity() {
    let cases = [
        "1+",
        "(1+2",
        "1+*2",
        "",
        "foo_bar_xyz",
        "_a+5",
        "(",
        ")",
        "1++2",
        "sin(",
        "ncr(1)",
    ];

    for expr in cases {
        assert_differential(expr);
    }
}

// ---------------------------------------------------------------------------
// 2. Property-Based Random Expression Generator (`proptest`)
// ---------------------------------------------------------------------------

fn arb_expr() -> impl Strategy<Value = String> {
    let leaf = prop_oneof![
        (-100.0..100.0f64).prop_map(|f| format!("{:.4}", f)),
        (-100..100i32).prop_map(|i| i.to_string()),
        Just("pi".to_string()),
        Just("e".to_string()),
    ];

    leaf.prop_recursive(
        4,  // 4 levels deep max
        64, // Max size 64 nodes
        10, // Items generated per level
        |inner| {
            prop_oneof![
                // Binary operators
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a} + {b})")),
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a} - {b})")),
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a} * {b})")),
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a} / {b})")),
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a} ^ {b})")),
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a} % {b})")),
                // Unary operators / Built-in functions
                inner.clone().prop_map(|a| format!("(-{a})")),
                inner.clone().prop_map(|a| format!("abs({a})")),
                inner.clone().prop_map(|a| format!("sin({a})")),
                inner.clone().prop_map(|a| format!("cos({a})")),
                inner.clone().prop_map(|a| format!("tan({a})")),
                inner.clone().prop_map(|a| format!("sqrt({a})")),
                inner.clone().prop_map(|a| format!("exp({a})")),
                inner.clone().prop_map(|a| format!("ln({a})")),
                inner.clone().prop_map(|a| format!("log10({a})")),
                inner.clone().prop_map(|a| format!("ceil({a})")),
                inner.clone().prop_map(|a| format!("floor({a})")),
                inner.clone().prop_map(|a| format!("fac({a})")),
                // Binary built-in functions
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("atan2({a}, {b})")),
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("pow({a}, {b})")),
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("ncr({a}, {b})")),
                (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("npr({a}, {b})")),
            ]
        },
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(250))]
    #[test]
    fn prop_differential_random_expressions(expr in arb_expr()) {
        let rust_res = tinyexpr_rs::interp(&expr, None);
        let (c_res, c_err) = eval_c_reference(&expr);

        if c_err != 0 {
            prop_assert!(rust_res.is_nan());
        } else {
            assert_close(rust_res, c_res, &expr);
        }
    }
}

//! Differential testing harness comparing Rust port against compiled C reference.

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

        let exe_name = if cfg!(windows) { "c_interp.exe" } else { "c_interp" };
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
        std::fs::write(&runner_c_path, runner_c_code)
            .expect("Failed to write c_interp_runner.c");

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

        assert!(binary_path.exists(), "Compiled C binary not found at {:?}", binary_path);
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

    let err: i32 = err_str
        .parse()
        .unwrap_or_else(|_| panic!("Failed to parse error code i32 from C output string: '{}'", err_str));

    (val, err)
}

#[test]
fn test_c_reference_basic_eval() {
    let (res, err) = eval_c_reference("1+2");
    assert_eq!(err, 0);
    assert_eq!(res, 3.0);
}

#[test]
fn test_c_reference_syntax_error() {
    let (res, err) = eval_c_reference("1+");
    assert_ne!(err, 0);
    assert!(res.is_nan());
}

#[test]
fn test_c_reference_functions_and_constants() {
    let (res, err) = eval_c_reference("sin(pi/2)");
    assert_eq!(err, 0);
    assert!((res - 1.0).abs() < 1e-12);
}


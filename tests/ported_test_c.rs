//! 1:1 translation of reference/smoke.c (original tinyexpr test suite)
#![allow(clippy::approx_constant)]

use std::sync::Arc;
use std::sync::Mutex;
use tinyexpr_rs::{compile, eval, interp, Expr, TeBinding, TeVariable};

struct TestCase {
    expr: &'static str,
    answer: f64,
}

struct TestEqu {
    expr1: &'static str,
    expr2: &'static str,
}

#[test]
fn test_results() {
    let cases = [
        TestCase {
            expr: "1",
            answer: 1.0,
        },
        TestCase {
            expr: "1 ",
            answer: 1.0,
        },
        TestCase {
            expr: "(1)",
            answer: 1.0,
        },
        TestCase {
            expr: "pi",
            answer: 3.14159,
        },
        TestCase {
            expr: "atan(1)*4 - pi",
            answer: 0.0,
        },
        TestCase {
            expr: "e",
            answer: 2.71828,
        },
        TestCase {
            expr: "2+1",
            answer: 2.0 + 1.0,
        },
        TestCase {
            expr: "(((2+(1))))",
            answer: 2.0 + 1.0,
        },
        TestCase {
            expr: "3+2",
            answer: 3.0 + 2.0,
        },
        TestCase {
            expr: "3+2+4",
            answer: 3.0 + 2.0 + 4.0,
        },
        TestCase {
            expr: "(3+2)+4",
            answer: 3.0 + 2.0 + 4.0,
        },
        TestCase {
            expr: "3+(2+4)",
            answer: 3.0 + 2.0 + 4.0,
        },
        TestCase {
            expr: "(3+2+4)",
            answer: 3.0 + 2.0 + 4.0,
        },
        TestCase {
            expr: "3*2*4",
            answer: 3.0 * 2.0 * 4.0,
        },
        TestCase {
            expr: "(3*2)*4",
            answer: (3.0 * 2.0) * 4.0,
        },
        TestCase {
            expr: "3*(2*4)",
            answer: 3.0 * (2.0 * 4.0),
        },
        TestCase {
            expr: "(3*2*4)",
            answer: 3.0 * 2.0 * 4.0,
        },
        TestCase {
            expr: "3-2-4",
            answer: 3.0 - 2.0 - 4.0,
        },
        TestCase {
            expr: "(3-2)-4",
            answer: (3.0 - 2.0) - 4.0,
        },
        TestCase {
            expr: "3-(2-4)",
            answer: 3.0 - (2.0 - 4.0),
        },
        TestCase {
            expr: "(3-2-4)",
            answer: 3.0 - 2.0 - 4.0,
        },
        TestCase {
            expr: "3/2/4",
            answer: 3.0 / 2.0 / 4.0,
        },
        TestCase {
            expr: "(3/2)/4",
            answer: (3.0 / 2.0) / 4.0,
        },
        TestCase {
            expr: "3/(2/4)",
            answer: 3.0 / (2.0 / 4.0),
        },
        TestCase {
            expr: "(3/2/4)",
            answer: 3.0 / 2.0 / 4.0,
        },
        TestCase {
            expr: "(3*2/4)",
            answer: 3.0 * 2.0 / 4.0,
        },
        TestCase {
            expr: "(3/2*4)",
            answer: 3.0 / 2.0 * 4.0,
        },
        TestCase {
            expr: "3*(2/4)",
            answer: 3.0 * (2.0 / 4.0),
        },
        TestCase {
            expr: "asin sin .5",
            answer: 0.5,
        },
        TestCase {
            expr: "sin asin .5",
            answer: 0.5,
        },
        TestCase {
            expr: "ln exp .5",
            answer: 0.5,
        },
        TestCase {
            expr: "exp ln .5",
            answer: 0.5,
        },
        TestCase {
            expr: "asin sin-.5",
            answer: -0.5,
        },
        TestCase {
            expr: "asin sin-0.5",
            answer: -0.5,
        },
        TestCase {
            expr: "asin sin -0.5",
            answer: -0.5,
        },
        TestCase {
            expr: "asin (sin -0.5)",
            answer: -0.5,
        },
        TestCase {
            expr: "asin (sin (-0.5))",
            answer: -0.5,
        },
        TestCase {
            expr: "asin sin (-0.5)",
            answer: -0.5,
        },
        TestCase {
            expr: "(asin sin (-0.5))",
            answer: -0.5,
        },
        TestCase {
            expr: "log10 1000",
            answer: 3.0,
        },
        TestCase {
            expr: "log10 1e3",
            answer: 3.0,
        },
        TestCase {
            expr: "log10 1000",
            answer: 3.0,
        },
        TestCase {
            expr: "log10 1e3",
            answer: 3.0,
        },
        TestCase {
            expr: "log10(1000)",
            answer: 3.0,
        },
        TestCase {
            expr: "log10(1e3)",
            answer: 3.0,
        },
        TestCase {
            expr: "log10 1.0e3",
            answer: 3.0,
        },
        TestCase {
            expr: "10^5*5e-5",
            answer: 5.0,
        },
        TestCase {
            expr: "log 1000",
            answer: 3.0,
        },
        TestCase {
            expr: "ln (e^10)",
            answer: 10.0,
        },
        TestCase {
            expr: "100^.5+1",
            answer: 11.0,
        },
        TestCase {
            expr: "100 ^.5+1",
            answer: 11.0,
        },
        TestCase {
            expr: "100^+.5+1",
            answer: 11.0,
        },
        TestCase {
            expr: "100^--.5+1",
            answer: 11.0,
        },
        TestCase {
            expr: "100^---+-++---++-+-+-.5+1",
            answer: 11.0,
        },
        TestCase {
            expr: "100^-.5+1",
            answer: 1.1,
        },
        TestCase {
            expr: "100^---.5+1",
            answer: 1.1,
        },
        TestCase {
            expr: "100^+---.5+1",
            answer: 1.1,
        },
        TestCase {
            expr: "1e2^+---.5e0+1e0",
            answer: 1.1,
        },
        TestCase {
            expr: "--(1e2^(+(-(-(-.5e0))))+1e0)",
            answer: 1.1,
        },
        TestCase {
            expr: "sqrt 100 + 7",
            answer: 17.0,
        },
        TestCase {
            expr: "sqrt 100 * 7",
            answer: 70.0,
        },
        TestCase {
            expr: "sqrt (100 * 100)",
            answer: 100.0,
        },
        TestCase {
            expr: "1,2",
            answer: 2.0,
        },
        TestCase {
            expr: "1,2+1",
            answer: 3.0,
        },
        TestCase {
            expr: "1+1,2+2,2+1",
            answer: 3.0,
        },
        TestCase {
            expr: "1,2,3",
            answer: 3.0,
        },
        TestCase {
            expr: "(1,2),3",
            answer: 3.0,
        },
        TestCase {
            expr: "1,(2,3)",
            answer: 3.0,
        },
        TestCase {
            expr: "-(1,(2,3))",
            answer: -3.0,
        },
        TestCase {
            expr: "2^2",
            answer: 4.0,
        },
        TestCase {
            expr: "pow(2,2)",
            answer: 4.0,
        },
        TestCase {
            expr: "atan2(1,1)",
            answer: 0.7854,
        },
        TestCase {
            expr: "atan2(1,2)",
            answer: 0.4636,
        },
        TestCase {
            expr: "atan2(2,1)",
            answer: 1.1071,
        },
        TestCase {
            expr: "atan2(3,4)",
            answer: 0.6435,
        },
        TestCase {
            expr: "atan2(3+3,4*2)",
            answer: 0.6435,
        },
        TestCase {
            expr: "atan2(3+3,(4*2))",
            answer: 0.6435,
        },
        TestCase {
            expr: "atan2((3+3),4*2)",
            answer: 0.6435,
        },
        TestCase {
            expr: "atan2((3+3),(4*2))",
            answer: 0.6435,
        },
    ];

    for tc in cases {
        let mut err = -1;
        let ev = interp(tc.expr, Some(&mut err));
        assert_eq!(
            err, 0,
            "FAILED parse/eval error for expression: {}",
            tc.expr
        );
        assert!(
            (ev - tc.answer).abs() < 1e-3,
            "FAILED value equality for {}: expected {}, got {}",
            tc.expr,
            tc.answer,
            ev
        );
    }
}

#[test]
fn test_syntax() {
    struct SyntaxErrorCase {
        expr: &'static str,
        expected_pos: i32,
    }

    let errors = [
        SyntaxErrorCase {
            expr: "",
            expected_pos: 1,
        },
        SyntaxErrorCase {
            expr: "1+",
            expected_pos: 2,
        },
        SyntaxErrorCase {
            expr: "1)",
            expected_pos: 2,
        },
        SyntaxErrorCase {
            expr: "(1",
            expected_pos: 2,
        },
        SyntaxErrorCase {
            expr: "1**1",
            expected_pos: 3,
        },
        SyntaxErrorCase {
            expr: "1*2(+4",
            expected_pos: 4,
        },
        SyntaxErrorCase {
            expr: "1*2(1+4",
            expected_pos: 4,
        },
        SyntaxErrorCase {
            expr: "a+5",
            expected_pos: 1,
        },
        SyntaxErrorCase {
            expr: "!+5",
            expected_pos: 1,
        },
        SyntaxErrorCase {
            expr: "_a+5",
            expected_pos: 1,
        },
        SyntaxErrorCase {
            expr: "#a+5",
            expected_pos: 1,
        },
        SyntaxErrorCase {
            expr: "1^^5",
            expected_pos: 3,
        },
        SyntaxErrorCase {
            expr: "1**5",
            expected_pos: 3,
        },
        SyntaxErrorCase {
            expr: "sin(cos5",
            expected_pos: 8,
        },
    ];

    for tc in errors {
        let mut err = 0;
        let r = interp(tc.expr, Some(&mut err));
        assert_eq!(
            err, tc.expected_pos,
            "FAILED position mismatch for {}",
            tc.expr
        );
        assert!(r.is_nan(), "FAILED expected NaN for {}", tc.expr);

        let res = compile(tc.expr, &[]);
        let err_obj = match res {
            Err(e) => e,
            Ok(_) => panic!("FAILED expected compile error for {}", tc.expr),
        };
        assert_eq!(
            err_obj.position as i32, tc.expected_pos,
            "FAILED compile error position for {}",
            tc.expr
        );

        let k = interp(tc.expr, None);
        assert!(
            k.is_nan(),
            "FAILED expected NaN without err for {}",
            tc.expr
        );
    }
}

#[test]
fn test_nans() {
    let nans = [
        "0/0",
        "1%0",
        "1%(1%0)",
        "(1%0)%1",
        "fac(-1)",
        "ncr(2, 4)",
        "ncr(-2, 4)",
        "ncr(2, -4)",
        "npr(2, 4)",
        "npr(-2, 4)",
        "npr(2, -4)",
    ];

    for expr in nans {
        let mut err = -1;
        let r = interp(expr, Some(&mut err));
        assert_eq!(err, 0, "FAILED unexpected error for {}", expr);
        assert!(r.is_nan(), "FAILED expected NaN for {}", expr);

        let ast = compile(expr, &[]).expect("Failed to compile valid syntax");
        let c = eval(&ast);
        assert!(c.is_nan(), "FAILED eval expected NaN for {}", expr);
    }
}

#[test]
fn test_infs() {
    let infs = [
        "1/0",
        "log(0)",
        "pow(2,10000000)",
        "fac(300)",
        "ncr(300,100)",
        "ncr(300000,100)",
        "ncr(300000,100)*8",
        "npr(3,2)*ncr(300000,100)",
        "npr(100,90)",
        "npr(30,25)",
    ];

    for expr in infs {
        let mut err = -1;
        let r = interp(expr, Some(&mut err));
        assert_eq!(err, 0, "FAILED unexpected error for {}", expr);
        assert!(r.is_infinite(), "FAILED expected Inf for {}", expr);

        let ast = compile(expr, &[]).expect("Failed to compile valid syntax");
        let c = eval(&ast);
        assert!(c.is_infinite(), "FAILED eval expected Inf for {}", expr);
    }
}

#[test]
#[allow(unused_assignments)]
fn test_variables() {
    let mut x: f64 = 0.0;
    let mut y: f64 = 0.0;
    let mut test: f64 = 0.0;

    let lookup = [
        TeVariable {
            name: "x",
            binding: TeBinding::RawPtr(&x as *const f64),
        },
        TeVariable {
            name: "y",
            binding: TeBinding::RawPtr(&y as *const f64),
        },
        TeVariable {
            name: "te_st",
            binding: TeBinding::RawPtr(&test as *const f64),
        },
    ];

    let expr1 = compile("cos x + sin y", &lookup[..2]).unwrap();
    let expr2 = compile("x+x+x-y", &lookup[..2]).unwrap();
    let expr3 = compile("x*y^3", &lookup[..2]).unwrap();
    let expr4 = compile("te_st+5", &lookup).unwrap();

    let mut y_val = 2.0;
    while y_val < 3.0 {
        y = y_val;
        let mut x_val = 0.0;
        while x_val < 5.0 {
            x = x_val;

            let ev1 = eval(&expr1);
            assert!((ev1 - (x.cos() + y.sin())).abs() < 1e-12);

            let ev2 = eval(&expr2);
            assert!((ev2 - (x + x + x - y)).abs() < 1e-12);

            let ev3 = eval(&expr3);
            assert!((ev3 - (x * y * y * y)).abs() < 1e-12);

            test = x;
            let ev4 = eval(&expr4);
            assert!((ev4 - (x + 5.0)).abs() < 1e-12);

            x_val += 1.0;
        }
        y_val += 1.0;
    }

    assert!(compile("xx*y^3", &lookup[..2]).is_err());
    assert!(compile("tes", &lookup).is_err());
    assert!(compile("sinn x", &lookup[..2]).is_err());
    assert!(compile("si x", &lookup[..2]).is_err());
}

fn cross_check(expr_str: &str, expected: f64, vars: &[TeVariable], x_val: f64, y_val: f64) {
    if expected.is_nan() {
        return;
    }
    let expr = compile(expr_str, vars).unwrap();
    let val = eval(&expr);
    assert!(
        (val - expected).abs() < 1e-5,
        "cross_check failed for {} at x={}, y={}: expected {}, got {}",
        expr_str,
        x_val,
        y_val,
        expected,
        val
    );
}

#[test]
fn test_functions() {
    let mut x: f64 = 0.0;
    let mut y: f64 = 0.0;
    let lookup = [
        TeVariable {
            name: "x",
            binding: TeBinding::RawPtr(&x as *const f64),
        },
        TeVariable {
            name: "y",
            binding: TeBinding::RawPtr(&y as *const f64),
        },
    ];

    let mut x_val = -5.0;
    while x_val < 5.0 {
        x = x_val;
        cross_check("abs x", x.abs(), &lookup, x, y);
        cross_check("acos x", x.acos(), &lookup, x, y);
        cross_check("asin x", x.asin(), &lookup, x, y);
        cross_check("atan x", x.atan(), &lookup, x, y);
        cross_check("ceil x", x.ceil(), &lookup, x, y);
        cross_check("cos x", x.cos(), &lookup, x, y);
        cross_check("cosh x", x.cosh(), &lookup, x, y);
        cross_check("exp x", x.exp(), &lookup, x, y);
        cross_check("floor x", x.floor(), &lookup, x, y);
        cross_check("ln x", x.ln(), &lookup, x, y);
        cross_check("log10 x", x.log10(), &lookup, x, y);
        cross_check("sin x", x.sin(), &lookup, x, y);
        cross_check("sinh x", x.sinh(), &lookup, x, y);
        cross_check("sqrt x", x.sqrt(), &lookup, x, y);
        cross_check("tan x", x.tan(), &lookup, x, y);
        cross_check("tanh x", x.tanh(), &lookup, x, y);

        let mut y_val = -2.0;
        while y_val < 2.0 {
            y = y_val;
            if x.abs() < 0.01 {
                break;
            }
            cross_check("atan2(x,y)", x.atan2(y), &lookup, x, y);
            cross_check("pow(x,y)", x.powf(y), &lookup, x, y);
            y_val += 0.2;
        }
        x_val += 0.2;
    }
}

fn sum0() -> f64 {
    6.0
}
fn sum1(a: f64) -> f64 {
    a * 2.0
}
fn sum2(a: f64, b: f64) -> f64 {
    a + b
}
fn sum3(a: f64, b: f64, c: f64) -> f64 {
    a + b + c
}
fn sum4(a: f64, b: f64, c: f64, d: f64) -> f64 {
    a + b + c + d
}
fn sum5(a: f64, b: f64, c: f64, d: f64, e: f64) -> f64 {
    a + b + c + d + e
}
fn sum6(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> f64 {
    a + b + c + d + e + f
}
fn sum7(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, g: f64) -> f64 {
    a + b + c + d + e + f + g
}

#[test]
fn test_dynamic() {
    let x: f64 = 2.0;
    let f: f64 = 5.0;

    let lookup = [
        TeVariable {
            name: "x",
            binding: TeBinding::Ref(&x),
        },
        TeVariable {
            name: "f",
            binding: TeBinding::Ref(&f),
        },
        TeVariable {
            name: "sum0",
            binding: TeBinding::Func0(sum0),
        },
        TeVariable {
            name: "sum1",
            binding: TeBinding::Func1(sum1),
        },
        TeVariable {
            name: "sum2",
            binding: TeBinding::Func2(sum2),
        },
        TeVariable {
            name: "sum3",
            binding: TeBinding::Func3(sum3),
        },
        TeVariable {
            name: "sum4",
            binding: TeBinding::Func4(sum4),
        },
        TeVariable {
            name: "sum5",
            binding: TeBinding::Func5(sum5),
        },
        TeVariable {
            name: "sum6",
            binding: TeBinding::Func6(sum6),
        },
        TeVariable {
            name: "sum7",
            binding: TeBinding::Func7(sum7),
        },
    ];

    let cases = [
        TestCase {
            expr: "x",
            answer: 2.0,
        },
        TestCase {
            expr: "f+x",
            answer: 7.0,
        },
        TestCase {
            expr: "x+x",
            answer: 4.0,
        },
        TestCase {
            expr: "x+f",
            answer: 7.0,
        },
        TestCase {
            expr: "f+f",
            answer: 10.0,
        },
        TestCase {
            expr: "f+sum0",
            answer: 11.0,
        },
        TestCase {
            expr: "sum0+sum0",
            answer: 12.0,
        },
        TestCase {
            expr: "sum0()+sum0",
            answer: 12.0,
        },
        TestCase {
            expr: "sum0+sum0()",
            answer: 12.0,
        },
        TestCase {
            expr: "sum0()+(0)+sum0()",
            answer: 12.0,
        },
        TestCase {
            expr: "sum1 sum0",
            answer: 12.0,
        },
        TestCase {
            expr: "sum1(sum0)",
            answer: 12.0,
        },
        TestCase {
            expr: "sum1 f",
            answer: 10.0,
        },
        TestCase {
            expr: "sum1 x",
            answer: 4.0,
        },
        TestCase {
            expr: "sum2 (sum0, x)",
            answer: 8.0,
        },
        TestCase {
            expr: "sum3 (sum0, x, 2)",
            answer: 10.0,
        },
        TestCase {
            expr: "sum2(2,3)",
            answer: 5.0,
        },
        TestCase {
            expr: "sum3(2,3,4)",
            answer: 9.0,
        },
        TestCase {
            expr: "sum4(2,3,4,5)",
            answer: 14.0,
        },
        TestCase {
            expr: "sum5(2,3,4,5,6)",
            answer: 20.0,
        },
        TestCase {
            expr: "sum6(2,3,4,5,6,7)",
            answer: 27.0,
        },
        TestCase {
            expr: "sum7(2,3,4,5,6,7,8)",
            answer: 35.0,
        },
    ];

    for tc in cases {
        let ex = compile(tc.expr, &lookup).expect("Compilation failed");
        let ev = eval(&ex);
        assert!(
            (ev - tc.answer).abs() < 1e-12,
            "Failed for {}: expected {}, got {}",
            tc.expr,
            tc.answer,
            ev
        );
    }
}

#[test]
fn test_closure() {
    let extra = Arc::new(Mutex::new(0.0f64));

    let extra0 = extra.clone();
    let clo0 = Arc::new(move || *extra0.lock().unwrap() + 6.0);

    let extra1 = extra.clone();
    let clo1 = Arc::new(move |a: f64| *extra1.lock().unwrap() + a * 2.0);

    let extra2 = extra.clone();
    let clo2 = Arc::new(move |a: f64, b: f64| *extra2.lock().unwrap() + a + b);

    let c_arr = [5.0, 6.0, 7.0, 8.0, 9.0];
    let cell = Arc::new(move |a: f64| c_arr[a as usize]);

    let lookup = [
        TeVariable {
            name: "c0",
            binding: TeBinding::Closure0(clo0),
        },
        TeVariable {
            name: "c1",
            binding: TeBinding::Closure1(clo1),
        },
        TeVariable {
            name: "c2",
            binding: TeBinding::Closure2(clo2),
        },
        TeVariable {
            name: "cell",
            binding: TeBinding::Closure1(cell),
        },
    ];

    let cases = [
        TestCase {
            expr: "c0",
            answer: 6.0,
        },
        TestCase {
            expr: "c1 4",
            answer: 8.0,
        },
        TestCase {
            expr: "c2 (10, 20)",
            answer: 30.0,
        },
    ];

    for tc in cases {
        let ex = compile(tc.expr, &lookup).expect("Compilation failed");

        *extra.lock().unwrap() = 0.0;
        let ev1 = eval(&ex);
        assert!((ev1 - (tc.answer + 0.0)).abs() < 1e-12);

        *extra.lock().unwrap() = 10.0;
        let ev2 = eval(&ex);
        assert!((ev2 - (tc.answer + 10.0)).abs() < 1e-12);
    }

    let cases2 = [
        TestCase {
            expr: "cell 0",
            answer: 5.0,
        },
        TestCase {
            expr: "cell 1",
            answer: 6.0,
        },
        TestCase {
            expr: "cell 0 + cell 1",
            answer: 11.0,
        },
        TestCase {
            expr: "cell 1 * cell 3 + cell 4",
            answer: 57.0,
        },
    ];

    for tc in cases2 {
        let ex = compile(tc.expr, &lookup).expect("Compilation failed");
        let ev = eval(&ex);
        assert!((ev - tc.answer).abs() < 1e-12);
    }
}

#[test]
fn test_optimize() {
    let cases = [
        TestCase {
            expr: "5+5",
            answer: 10.0,
        },
        TestCase {
            expr: "pow(2,2)",
            answer: 4.0,
        },
        TestCase {
            expr: "sqrt 100",
            answer: 10.0,
        },
        TestCase {
            expr: "pi * 2",
            answer: 6.2832,
        },
    ];

    for tc in cases {
        let ex = compile(tc.expr, &[]).expect("Compilation failed");
        if let Expr::Constant(val) = ex {
            assert!(
                (val - tc.answer).abs() < 1e-4,
                "Folded constant mismatch for {}: expected {}, got {}",
                tc.expr,
                tc.answer,
                val
            );
        } else {
            panic!(
                "Expected AST root to be optimized to Expr::Constant for {}",
                tc.expr
            );
        }
        let ev = eval(&ex);
        assert!((ev - tc.answer).abs() < 1e-4);
    }
}

#[test]
fn test_pow() {
    let cases = [
        TestEqu {
            expr1: "2^3^4",
            expr2: "(2^3)^4",
        },
        TestEqu {
            expr1: "-2^2",
            expr2: "(-2)^2",
        },
        TestEqu {
            expr1: "(-2)^2",
            expr2: "4",
        },
        TestEqu {
            expr1: "--2^2",
            expr2: "2^2",
        },
        TestEqu {
            expr1: "---2^2",
            expr2: "(-2)^2",
        },
        TestEqu {
            expr1: "-2^2",
            expr2: "4",
        },
        TestEqu {
            expr1: "2^1.1^1.2^1.3",
            expr2: "((2^1.1)^1.2)^1.3",
        },
        TestEqu {
            expr1: "-a^b",
            expr2: "(-a)^b",
        },
        TestEqu {
            expr1: "-a^-b",
            expr2: "(-a)^(-b)",
        },
        TestEqu {
            expr1: "1^0",
            expr2: "1",
        },
        TestEqu {
            expr1: "(1)^0",
            expr2: "1",
        },
        TestEqu {
            expr1: "(-1)^0",
            expr2: "1",
        },
        TestEqu {
            expr1: "(-5)^0",
            expr2: "1",
        },
        TestEqu {
            expr1: "-2^-3^-4",
            expr2: "((-2)^(-3))^(-4)",
        },
    ];

    let a: f64 = 2.0;
    let b: f64 = 3.0;
    let lookup = [
        TeVariable {
            name: "a",
            binding: TeBinding::Ref(&a),
        },
        TeVariable {
            name: "b",
            binding: TeBinding::Ref(&b),
        },
    ];

    for tc in cases {
        let ex1 = compile(tc.expr1, &lookup).expect("Compilation failed expr1");
        let ex2 = compile(tc.expr2, &lookup).expect("Compilation failed expr2");

        let r1 = eval(&ex1);
        let r2 = eval(&ex2);

        assert!(
            (r1 - r2).abs() < 1e-12,
            "Failed pow equivalence: {} ({}) <> {} ({})",
            tc.expr1,
            r1,
            tc.expr2,
            r2
        );
    }
}

#[test]
fn test_combinatorics() {
    let cases = [
        TestCase {
            expr: "fac(0)",
            answer: 1.0,
        },
        TestCase {
            expr: "fac(0.2)",
            answer: 1.0,
        },
        TestCase {
            expr: "fac(1)",
            answer: 1.0,
        },
        TestCase {
            expr: "fac(2)",
            answer: 2.0,
        },
        TestCase {
            expr: "fac(3)",
            answer: 6.0,
        },
        TestCase {
            expr: "fac(4.8)",
            answer: 24.0,
        },
        TestCase {
            expr: "fac(10)",
            answer: 3628800.0,
        },
        TestCase {
            expr: "ncr(0,0)",
            answer: 1.0,
        },
        TestCase {
            expr: "ncr(10,1)",
            answer: 10.0,
        },
        TestCase {
            expr: "ncr(10,0)",
            answer: 1.0,
        },
        TestCase {
            expr: "ncr(10,10)",
            answer: 1.0,
        },
        TestCase {
            expr: "ncr(16,7)",
            answer: 11440.0,
        },
        TestCase {
            expr: "ncr(16,9)",
            answer: 11440.0,
        },
        TestCase {
            expr: "ncr(100,95)",
            answer: 75287520.0,
        },
        TestCase {
            expr: "npr(0,0)",
            answer: 1.0,
        },
        TestCase {
            expr: "npr(10,1)",
            answer: 10.0,
        },
        TestCase {
            expr: "npr(10,0)",
            answer: 1.0,
        },
        TestCase {
            expr: "npr(10,10)",
            answer: 3628800.0,
        },
        TestCase {
            expr: "npr(20,5)",
            answer: 1860480.0,
        },
        TestCase {
            expr: "npr(100,4)",
            answer: 94109400.0,
        },
    ];

    for tc in cases {
        let mut err = -1;
        let ev = interp(tc.expr, Some(&mut err));
        assert_eq!(err, 0, "FAILED error state for {}", tc.expr);
        assert!(
            (ev - tc.answer).abs() < 1e-5,
            "FAILED answer parity for {}: expected {}, got {}",
            tc.expr,
            tc.answer,
            ev
        );
    }
}

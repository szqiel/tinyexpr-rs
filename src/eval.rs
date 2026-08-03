//! Evaluation engine and built-in function library for TinyExpr AST expressions.

use std::sync::Arc;

pub type Function0 = fn() -> f64;
pub type Function1 = fn(f64) -> f64;
pub type Function2 = fn(f64, f64) -> f64;
pub type Function3 = fn(f64, f64, f64) -> f64;
pub type Function4 = fn(f64, f64, f64, f64) -> f64;
pub type Function5 = fn(f64, f64, f64, f64, f64) -> f64;
pub type Function6 = fn(f64, f64, f64, f64, f64, f64) -> f64;
pub type Function7 = fn(f64, f64, f64, f64, f64, f64, f64) -> f64;

#[derive(Clone)]
pub enum FunctionFn {
    F0(Function0),
    F1(Function1),
    F2(Function2),
    F3(Function3),
    F4(Function4),
    F5(Function5),
    F6(Function6),
    F7(Function7),
}

pub type Closure0 = Arc<dyn Fn() -> f64 + Send + Sync>;
pub type Closure1 = Arc<dyn Fn(f64) -> f64 + Send + Sync>;
pub type Closure2 = Arc<dyn Fn(f64, f64) -> f64 + Send + Sync>;
pub type Closure3 = Arc<dyn Fn(f64, f64, f64) -> f64 + Send + Sync>;
pub type Closure4 = Arc<dyn Fn(f64, f64, f64, f64) -> f64 + Send + Sync>;
pub type Closure5 = Arc<dyn Fn(f64, f64, f64, f64, f64) -> f64 + Send + Sync>;
pub type Closure6 = Arc<dyn Fn(f64, f64, f64, f64, f64, f64) -> f64 + Send + Sync>;
pub type Closure7 = Arc<dyn Fn(f64, f64, f64, f64, f64, f64, f64) -> f64 + Send + Sync>;

#[derive(Clone)]
pub enum ClosureFn {
    C0(Closure0),
    C1(Closure1),
    C2(Closure2),
    C3(Closure3),
    C4(Closure4),
    C5(Closure5),
    C6(Closure6),
    C7(Closure7),
}

#[derive(Clone)]
pub enum VarBinding<'a> {
    Value(f64),
    Ref(&'a f64),
    RawPtr(*const f64),
}

impl<'a> VarBinding<'a> {
    pub fn get(&self) -> f64 {
        match self {
            VarBinding::Value(v) => *v,
            VarBinding::Ref(r) => **r,
            VarBinding::RawPtr(ptr) => {
                if ptr.is_null() {
                    f64::NAN
                } else {
                    // SAFETY: `ptr` was verified to be non-null above. The caller supplying a raw pointer via `TeBinding::RawPtr` guarantees that `ptr` points to a valid, properly aligned `f64` memory location live during evaluation.
                    unsafe { **ptr }
                }
            }
        }
    }
}

#[derive(Clone)]
pub enum Expr<'a> {
    Constant(f64),
    Variable {
        name: String,
        binding: VarBinding<'a>,
    },
    FunctionCall {
        name: String,
        func: FunctionFn,
        args: Vec<Expr<'a>>,
        is_pure: bool,
    },
    ClosureCall {
        name: String,
        closure: ClosureFn,
        args: Vec<Expr<'a>>,
        is_pure: bool,
    },
}

/// Evaluates an AST expression recursively.
pub fn eval<'a>(expr: &Expr<'a>) -> f64 {
    match expr {
        Expr::Constant(val) => *val,
        Expr::Variable { binding, .. } => binding.get(),
        Expr::FunctionCall { func, args, .. } => match (func, args.as_slice()) {
            (FunctionFn::F0(f), []) => f(),
            (FunctionFn::F1(f), [a0]) => f(eval(a0)),
            (FunctionFn::F2(f), [a0, a1]) => f(eval(a0), eval(a1)),
            (FunctionFn::F3(f), [a0, a1, a2]) => f(eval(a0), eval(a1), eval(a2)),
            (FunctionFn::F4(f), [a0, a1, a2, a3]) => f(eval(a0), eval(a1), eval(a2), eval(a3)),
            (FunctionFn::F5(f), [a0, a1, a2, a3, a4]) => {
                f(eval(a0), eval(a1), eval(a2), eval(a3), eval(a4))
            }
            (FunctionFn::F6(f), [a0, a1, a2, a3, a4, a5]) => {
                f(eval(a0), eval(a1), eval(a2), eval(a3), eval(a4), eval(a5))
            }
            (FunctionFn::F7(f), [a0, a1, a2, a3, a4, a5, a6]) => f(
                eval(a0),
                eval(a1),
                eval(a2),
                eval(a3),
                eval(a4),
                eval(a5),
                eval(a6),
            ),
            _ => eval_invalid_call(args),
        },
        Expr::ClosureCall { closure, args, .. } => match (closure, args.as_slice()) {
            (ClosureFn::C0(c), []) => c(),
            (ClosureFn::C1(c), [a0]) => c(eval(a0)),
            (ClosureFn::C2(c), [a0, a1]) => c(eval(a0), eval(a1)),
            (ClosureFn::C3(c), [a0, a1, a2]) => c(eval(a0), eval(a1), eval(a2)),
            (ClosureFn::C4(c), [a0, a1, a2, a3]) => c(eval(a0), eval(a1), eval(a2), eval(a3)),
            (ClosureFn::C5(c), [a0, a1, a2, a3, a4]) => {
                c(eval(a0), eval(a1), eval(a2), eval(a3), eval(a4))
            }
            (ClosureFn::C6(c), [a0, a1, a2, a3, a4, a5]) => {
                c(eval(a0), eval(a1), eval(a2), eval(a3), eval(a4), eval(a5))
            }
            (ClosureFn::C7(c), [a0, a1, a2, a3, a4, a5, a6]) => c(
                eval(a0),
                eval(a1),
                eval(a2),
                eval(a3),
                eval(a4),
                eval(a5),
                eval(a6),
            ),
            _ => eval_invalid_call(args),
        },
    }
}

/// Preserves the old evaluator's left-to-right evaluation for malformed public ASTs.
fn eval_invalid_call(args: &[Expr<'_>]) -> f64 {
    for arg in args {
        let _ = eval(arg);
    }
    f64::NAN
}

// Built-in functions matching C reference exactly
pub fn pi() -> f64 {
    std::f64::consts::PI
}

pub fn e() -> f64 {
    std::f64::consts::E
}

type CULong = std::os::raw::c_ulong;

pub fn fac(a: f64) -> f64 {
    if a < 0.0 {
        return f64::NAN;
    }
    if a > (u32::MAX as f64) {
        return f64::INFINITY;
    }
    let ua = a as u32;
    let mut result: CULong = 1;
    for i in 1..=ua {
        let i_ulong = i as CULong;
        if i_ulong > CULong::MAX / result {
            return f64::INFINITY;
        }
        result *= i_ulong;
    }
    result as f64
}

pub fn ncr(n: f64, r: f64) -> f64 {
    if n < 0.0 || r < 0.0 || n < r {
        return f64::NAN;
    }
    if n > (u32::MAX as f64) || r > (u32::MAX as f64) {
        return f64::INFINITY;
    }
    let un = (n as u32) as CULong;
    let mut ur = (r as u32) as CULong;
    let mut result: CULong = 1;
    if ur > un / 2 {
        ur = un.wrapping_sub(ur);
    }
    let mut i: CULong = 1;
    while i <= ur {
        let term = un.wrapping_sub(ur).wrapping_add(i);
        if term == 0 || result > CULong::MAX / term {
            return f64::INFINITY;
        }
        result *= term;
        result /= i;
        i += 1;
    }
    result as f64
}

pub fn npr(n: f64, r: f64) -> f64 {
    ncr(n, r) * fac(r)
}

pub fn add(a: f64, b: f64) -> f64 {
    a + b
}

pub fn sub(a: f64, b: f64) -> f64 {
    a - b
}

pub fn mul(a: f64, b: f64) -> f64 {
    a * b
}

pub fn divide(a: f64, b: f64) -> f64 {
    a / b
}

pub fn pow(a: f64, b: f64) -> f64 {
    a.powf(b)
}

pub fn fmod(a: f64, b: f64) -> f64 {
    a % b
}

pub fn negate(a: f64) -> f64 {
    -a
}

pub fn comma(_a: f64, b: f64) -> f64 {
    b
}

#[derive(Clone)]
pub struct BuiltinVar {
    pub name: &'static str,
    pub func: FunctionFn,
    pub arity: usize,
}

// Builtin functions table in alphabetical order for binary search
pub static BUILTIN_FUNCTIONS: &[BuiltinVar] = &[
    BuiltinVar {
        name: "abs",
        func: FunctionFn::F1(f64::abs),
        arity: 1,
    },
    BuiltinVar {
        name: "acos",
        func: FunctionFn::F1(f64::acos),
        arity: 1,
    },
    BuiltinVar {
        name: "asin",
        func: FunctionFn::F1(f64::asin),
        arity: 1,
    },
    BuiltinVar {
        name: "atan",
        func: FunctionFn::F1(f64::atan),
        arity: 1,
    },
    BuiltinVar {
        name: "atan2",
        func: FunctionFn::F2(f64::atan2),
        arity: 2,
    },
    BuiltinVar {
        name: "ceil",
        func: FunctionFn::F1(f64::ceil),
        arity: 1,
    },
    BuiltinVar {
        name: "cos",
        func: FunctionFn::F1(f64::cos),
        arity: 1,
    },
    BuiltinVar {
        name: "cosh",
        func: FunctionFn::F1(f64::cosh),
        arity: 1,
    },
    BuiltinVar {
        name: "e",
        func: FunctionFn::F0(e),
        arity: 0,
    },
    BuiltinVar {
        name: "exp",
        func: FunctionFn::F1(f64::exp),
        arity: 1,
    },
    BuiltinVar {
        name: "fac",
        func: FunctionFn::F1(fac),
        arity: 1,
    },
    BuiltinVar {
        name: "floor",
        func: FunctionFn::F1(f64::floor),
        arity: 1,
    },
    BuiltinVar {
        name: "ln",
        func: FunctionFn::F1(f64::ln),
        arity: 1,
    },
    BuiltinVar {
        name: "log",
        func: FunctionFn::F1(f64::log10),
        arity: 1,
    }, // Default log = log10
    BuiltinVar {
        name: "log10",
        func: FunctionFn::F1(f64::log10),
        arity: 1,
    },
    BuiltinVar {
        name: "ncr",
        func: FunctionFn::F2(ncr),
        arity: 2,
    },
    BuiltinVar {
        name: "npr",
        func: FunctionFn::F2(npr),
        arity: 2,
    },
    BuiltinVar {
        name: "pi",
        func: FunctionFn::F0(pi),
        arity: 0,
    },
    BuiltinVar {
        name: "pow",
        func: FunctionFn::F2(pow),
        arity: 2,
    },
    BuiltinVar {
        name: "sin",
        func: FunctionFn::F1(f64::sin),
        arity: 1,
    },
    BuiltinVar {
        name: "sinh",
        func: FunctionFn::F1(f64::sinh),
        arity: 1,
    },
    BuiltinVar {
        name: "sqrt",
        func: FunctionFn::F1(f64::sqrt),
        arity: 1,
    },
    BuiltinVar {
        name: "tan",
        func: FunctionFn::F1(f64::tan),
        arity: 1,
    },
    BuiltinVar {
        name: "tanh",
        func: FunctionFn::F1(f64::tanh),
        arity: 1,
    },
];

pub fn find_builtin(name: &str) -> Option<&'static BuiltinVar> {
    BUILTIN_FUNCTIONS
        .binary_search_by(|v| v.name.cmp(name))
        .ok()
        .map(|idx| &BUILTIN_FUNCTIONS[idx])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_math_functions() {
        assert_eq!(pi(), std::f64::consts::PI);
        assert_eq!(e(), std::f64::consts::E);
        assert_eq!(fac(5.0), 120.0);
        assert_eq!(ncr(5.0, 2.0), 10.0);
        assert_eq!(npr(5.0, 2.0), 20.0);
    }

    #[test]
    fn test_builtin_lookup() {
        assert!(find_builtin("sin").is_some());
        assert_eq!(find_builtin("sin").unwrap().arity, 1);
        assert!(find_builtin("atan2").is_some());
        assert_eq!(find_builtin("atan2").unwrap().arity, 2);
        assert!(find_builtin("nonexistent").is_none());
    }
}

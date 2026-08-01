//! Evaluation engine for TinyExpr AST expressions.

use crate::parser::Expr;

pub fn eval(expr: &Expr) -> f64 {
    match expr {
        Expr::Constant(val) => *val,
    }
}

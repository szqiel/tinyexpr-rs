//! TinyExpr Rust Library - Safe C to Rust Port of tinyexpr

pub mod error;
pub mod eval;
pub mod lexer;
pub mod parser;

pub use error::{ParseError, ParseErrorKind};
pub use eval::eval;

/// Parses and evaluates an expression string.
/// Returns NaN on parse error, matching C `te_interp` behavior.
pub fn interp(expression: &str, error: Option<&mut i32>) -> f64 {
    // Stub implementation for scaffolding
    let _ = (expression, error);
    f64::NAN
}

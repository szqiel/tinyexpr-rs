//! TinyExpr Rust Library — Safe, pure C-to-Rust port of `codeplea/tinyexpr`.
//!
//! Provides fast recursive descent parsing, AST constant folding, variable/closure binding,
//! and complete behavioral equivalence with original C tinyexpr.

pub mod error;
pub mod eval;
pub mod lexer;
pub mod parser;

pub use error::{ParseError, ParseErrorKind};
pub use eval::{eval, Expr};
pub use parser::{Parser, TeBinding, TeVariable};

/// Parses input expression, evaluates it once, and returns the result `f64`.
///
/// Matches C `te_interp` behavior:
/// - On success: returns evaluated result `f64`, populating `error` with `0` if provided.
/// - On parse error: returns `f64::NAN`, populating `error` with 1-based character position if provided.
pub fn interp(expression: &str, mut error: Option<&mut i32>) -> f64 {
    let mut parser = Parser::new(expression, &[]);
    match parser.parse() {
        Ok(ast) => {
            if let Some(err) = error.as_deref_mut() {
                *err = 0;
            }
            eval(&ast)
        }
        Err(parse_err) => {
            if let Some(err) = error.as_deref_mut() {
                *err = parse_err.position as i32;
            }
            f64::NAN
        }
    }
}

/// Parses expression string with custom variable/function bindings and returns an AST.
///
/// Returns `Result<Expr, ParseError>` preserving full diagnostic error position and kind.
pub fn compile<'a, 'b>(
    expression: &'a str,
    variables: &'b [TeVariable<'b>],
) -> Result<Expr<'b>, ParseError> {
    let mut parser = Parser::new(expression, variables);
    parser.parse()
}

/// Prints indentation-formatted representation of the AST syntax tree to stdout (mirrors C `te_print`).
pub fn print_tree(expr: &Expr) {
    print_tree_internal(expr, 0);
}

fn print_tree_internal(expr: &Expr, depth: usize) {
    let indent = " ".repeat(depth);
    match expr {
        Expr::Constant(val) => {
            println!("{indent}{val}");
        }
        Expr::Variable { name, .. } => {
            println!("{indent}bound {name}");
        }
        Expr::FunctionCall { name, args, .. } => {
            println!("{indent}f{} {}", args.len(), name);
            for arg in args {
                print_tree_internal(arg, depth + 1);
            }
        }
        Expr::ClosureCall { name, args, .. } => {
            println!("{indent}c{} {}", args.len(), name);
            for arg in args {
                print_tree_internal(arg, depth + 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_interp_basic() {
        let mut err = -1;
        let res = interp("2 + 3 * 4", Some(&mut err));
        assert_eq!(err, 0);
        assert_eq!(res, 14.0);
    }

    #[test]
    fn test_interp_error_position() {
        let mut err = 0;
        let res = interp("1 +", Some(&mut err));
        assert!(res.is_nan());
        assert_ne!(err, 0);
    }

    #[test]
    fn test_compile_and_eval() {
        let x_val = 10.0;
        let vars = [TeVariable {
            name: "x",
            binding: TeBinding::Ref(&x_val),
        }];
        let ast = compile("x^2 + 5", &vars).unwrap();
        assert_eq!(eval(&ast), 105.0);
    }
}

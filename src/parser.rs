//! Recursive descent parser for TinyExpr expressions.
//!
//! Preserves exact operator precedence, associativity, and constant folding optimization
//! matching original C `tinyexpr.c`.

use crate::error::{ParseError, ParseErrorKind};
use crate::eval::{
    add, comma, divide, eval, fmod, mul, negate, pow, sub, BuiltinVar, ClosureFn, Expr, FunctionFn,
    VarBinding,
};
use crate::lexer::{InfixOp, Token, Tokenizer};

/// External variable or function binding definition passed during compilation.
#[derive(Clone)]
pub struct TeVariable<'a> {
    pub name: &'a str,
    pub binding: TeBinding<'a>,
}

#[derive(Clone)]
pub enum TeBinding<'a> {
    Value(f64),
    Ref(&'a f64),
    RawPtr(*const f64),
    Func0(fn() -> f64),
    Func1(fn(f64) -> f64),
    Func2(fn(f64, f64) -> f64),
    Func3(fn(f64, f64, f64) -> f64),
    Func4(fn(f64, f64, f64, f64) -> f64),
    Func5(fn(f64, f64, f64, f64, f64) -> f64),
    Func6(fn(f64, f64, f64, f64, f64, f64) -> f64),
    Func7(fn(f64, f64, f64, f64, f64, f64, f64) -> f64),
    Closure0(crate::eval::Closure0),
    Closure1(crate::eval::Closure1),
    Closure2(crate::eval::Closure2),
    Closure3(crate::eval::Closure3),
    Closure4(crate::eval::Closure4),
    Closure5(crate::eval::Closure5),
    Closure6(crate::eval::Closure6),
    Closure7(crate::eval::Closure7),
}

pub struct Parser<'a, 'b> {
    tokenizer: Tokenizer<'a>,
    current_token: Token<'a>,
    current_pos: usize,
    user_vars: &'b [TeVariable<'b>],
}

impl<'a, 'b> Parser<'a, 'b> {
    pub fn new(input: &'a str, user_vars: &'b [TeVariable<'b>]) -> Self {
        let mut tokenizer = Tokenizer::new(input);
        let (current_token, current_pos) = tokenizer.next_token();
        Self {
            tokenizer,
            current_token,
            current_pos,
            user_vars,
        }
    }

    fn advance(&mut self) {
        let (next_tok, next_pos) = self.tokenizer.next_token();
        self.current_token = next_tok;
        self.current_pos = next_pos;
    }

    /// Primary parse method. Parses expression string and performs constant folding.
    pub fn parse(&mut self) -> Result<Expr<'b>, ParseError> {
        if self.tokenizer.input().trim().is_empty() {
            return Err(ParseError::new(1, ParseErrorKind::EmptyExpression));
        }

        let mut root = self.parse_list()?;

        if self.current_token != Token::End {
            let pos = if self.current_pos == 0 {
                1
            } else {
                self.current_pos
            };
            return Err(ParseError::new(pos, ParseErrorKind::UnexpectedToken));
        }

        optimize(&mut root);
        Ok(root)
    }

    /// `<list>` = `<expr>` `{"," <expr>}`
    fn parse_list(&mut self) -> Result<Expr<'b>, ParseError> {
        let mut left = self.parse_expr()?;

        while self.current_token == Token::Comma {
            self.advance();
            let right = self.parse_expr()?;
            left = Expr::FunctionCall {
                name: ",".to_string(),
                func: FunctionFn::F2(comma),
                args: vec![left, right],
                is_pure: true,
            };
        }

        Ok(left)
    }

    /// `<expr>` = `<term>` `{("+" | "-") <term>}`
    fn parse_expr(&mut self) -> Result<Expr<'b>, ParseError> {
        let mut left = self.parse_term()?;

        while let Token::InfixOp(op) = self.current_token {
            if op == InfixOp::Add || op == InfixOp::Sub {
                let func_ptr = if op == InfixOp::Add { add } else { sub };
                let op_name = if op == InfixOp::Add { "+" } else { "-" };
                self.advance();
                let right = self.parse_term()?;
                left = Expr::FunctionCall {
                    name: op_name.to_string(),
                    func: FunctionFn::F2(func_ptr),
                    args: vec![left, right],
                    is_pure: true,
                };
            } else {
                break;
            }
        }

        Ok(left)
    }

    /// `<term>` = `<factor>` `{("*" | "/" | "%") <factor>}`
    fn parse_term(&mut self) -> Result<Expr<'b>, ParseError> {
        let mut left = self.parse_factor()?;

        while let Token::InfixOp(op) = self.current_token {
            if op == InfixOp::Mul || op == InfixOp::Div || op == InfixOp::Mod {
                let (func_ptr, op_name) = match op {
                    InfixOp::Mul => (mul as fn(f64, f64) -> f64, "*"),
                    InfixOp::Div => (divide as fn(f64, f64) -> f64, "/"),
                    InfixOp::Mod => (fmod as fn(f64, f64) -> f64, "%"),
                    _ => unreachable!(),
                };
                self.advance();
                let right = self.parse_factor()?;
                left = Expr::FunctionCall {
                    name: op_name.to_string(),
                    func: FunctionFn::F2(func_ptr),
                    args: vec![left, right],
                    is_pure: true,
                };
            } else {
                break;
            }
        }

        Ok(left)
    }

    /// `<factor>` = `<power>` `{"^" <power>}` (Left-to-Right default)
    fn parse_factor(&mut self) -> Result<Expr<'b>, ParseError> {
        let mut left = self.parse_power()?;

        while self.current_token == Token::InfixOp(InfixOp::Pow) {
            self.advance();
            let right = self.parse_power()?;
            left = Expr::FunctionCall {
                name: "^".to_string(),
                func: FunctionFn::F2(pow),
                args: vec![left, right],
                is_pure: true,
            };
        }

        Ok(left)
    }

    /// `<power>` = `{("-" | "+")}` `<base>`
    fn parse_power(&mut self) -> Result<Expr<'b>, ParseError> {
        let mut sign = 1i32;

        while let Token::InfixOp(op) = self.current_token {
            if op == InfixOp::Add || op == InfixOp::Sub {
                if op == InfixOp::Sub {
                    sign = -sign;
                }
                self.advance();
            } else {
                break;
            }
        }

        let base_expr = self.parse_base()?;

        if sign == 1 {
            Ok(base_expr)
        } else {
            Ok(Expr::FunctionCall {
                name: "negate".to_string(),
                func: FunctionFn::F1(negate),
                args: vec![base_expr],
                is_pure: true,
            })
        }
    }

    /// `<base>` = `<constant>` | `<variable>` | `<function-0>` `{"(" ")"}` | `<function-1>` `<power>` | `<function-X>` `"("` `<expr>` `{"," <expr>}` `")"` | `"("` `<list>` `")"`
    fn parse_base(&mut self) -> Result<Expr<'b>, ParseError> {
        match self.current_token.clone() {
            Token::Number(val) => {
                self.advance();
                Ok(Expr::Constant(val))
            }

            Token::Identifier(name) => {
                // 1. Check user defined lookup table first
                if let Some(user_var) = self.find_user_var(name) {
                    return self.parse_user_binding(user_var);
                }

                // 2. Check built-in functions & constants
                if let Some(builtin) = crate::eval::find_builtin(name) {
                    return self.parse_builtin(builtin);
                }

                let pos = if self.current_pos == 0 {
                    1
                } else {
                    self.current_pos
                };
                Err(ParseError::new(pos, ParseErrorKind::UnknownSymbol))
            }

            Token::OpenParen => {
                self.advance();
                let inner = self.parse_list()?;
                if self.current_token != Token::CloseParen {
                    let pos = if self.current_pos == 0 {
                        1
                    } else {
                        self.current_pos
                    };
                    return Err(ParseError::new(pos, ParseErrorKind::UnclosedParen));
                }
                self.advance();
                Ok(inner)
            }

            _ => {
                let pos = if self.current_pos == 0 {
                    1
                } else {
                    self.current_pos
                };
                Err(ParseError::new(pos, ParseErrorKind::UnexpectedToken))
            }
        }
    }

    fn find_user_var(&self, name: &str) -> Option<&'b TeVariable<'b>> {
        self.user_vars.iter().find(|v| v.name == name)
    }

    fn parse_user_binding(&mut self, var: &'b TeVariable<'b>) -> Result<Expr<'b>, ParseError> {
        let name_str = var.name.to_string();
        self.advance();

        match &var.binding {
            TeBinding::Value(val) => Ok(Expr::Constant(*val)),
            TeBinding::Ref(r) => Ok(Expr::Variable {
                name: name_str,
                binding: VarBinding::Ref(r),
            }),
            TeBinding::RawPtr(ptr) => Ok(Expr::Variable {
                name: name_str,
                binding: VarBinding::RawPtr(*ptr),
            }),
            TeBinding::Func0(f) => {
                self.consume_optional_empty_parens()?;
                Ok(Expr::FunctionCall {
                    name: name_str,
                    func: FunctionFn::F0(*f),
                    args: vec![],
                    is_pure: true,
                })
            }
            TeBinding::Func1(f) => {
                let arg = self.parse_power()?;
                Ok(Expr::FunctionCall {
                    name: name_str,
                    func: FunctionFn::F1(*f),
                    args: vec![arg],
                    is_pure: true,
                })
            }
            TeBinding::Func2(f) => self.parse_func_args_expr(2, FunctionFn::F2(*f), name_str),
            TeBinding::Func3(f) => self.parse_func_args_expr(3, FunctionFn::F3(*f), name_str),
            TeBinding::Func4(f) => self.parse_func_args_expr(4, FunctionFn::F4(*f), name_str),
            TeBinding::Func5(f) => self.parse_func_args_expr(5, FunctionFn::F5(*f), name_str),
            TeBinding::Func6(f) => self.parse_func_args_expr(6, FunctionFn::F6(*f), name_str),
            TeBinding::Func7(f) => self.parse_func_args_expr(7, FunctionFn::F7(*f), name_str),
            TeBinding::Closure0(c) => {
                self.consume_optional_empty_parens()?;
                Ok(Expr::ClosureCall {
                    name: name_str,
                    closure: ClosureFn::C0(c.clone()),
                    args: vec![],
                    is_pure: false,
                })
            }
            TeBinding::Closure1(c) => {
                let arg = self.parse_power()?;
                Ok(Expr::ClosureCall {
                    name: name_str,
                    closure: ClosureFn::C1(c.clone()),
                    args: vec![arg],
                    is_pure: false,
                })
            }
            TeBinding::Closure2(c) => {
                self.parse_closure_args_expr(2, ClosureFn::C2(c.clone()), name_str)
            }
            TeBinding::Closure3(c) => {
                self.parse_closure_args_expr(3, ClosureFn::C3(c.clone()), name_str)
            }
            TeBinding::Closure4(c) => {
                self.parse_closure_args_expr(4, ClosureFn::C4(c.clone()), name_str)
            }
            TeBinding::Closure5(c) => {
                self.parse_closure_args_expr(5, ClosureFn::C5(c.clone()), name_str)
            }
            TeBinding::Closure6(c) => {
                self.parse_closure_args_expr(6, ClosureFn::C6(c.clone()), name_str)
            }
            TeBinding::Closure7(c) => {
                self.parse_closure_args_expr(7, ClosureFn::C7(c.clone()), name_str)
            }
        }
    }

    fn parse_builtin(&mut self, builtin: &BuiltinVar) -> Result<Expr<'b>, ParseError> {
        let name_str = builtin.name.to_string();
        self.advance();

        match builtin.arity {
            0 => {
                self.consume_optional_empty_parens()?;
                Ok(Expr::FunctionCall {
                    name: name_str,
                    func: builtin.func.clone(),
                    args: vec![],
                    is_pure: true,
                })
            }
            1 => {
                // Arity 1 function can be followed by power expression without parens (e.g. `asin sin .5`)
                let arg = self.parse_power()?;
                Ok(Expr::FunctionCall {
                    name: name_str,
                    func: builtin.func.clone(),
                    args: vec![arg],
                    is_pure: true,
                })
            }
            arity => self.parse_func_args_expr(arity, builtin.func.clone(), name_str),
        }
    }

    fn consume_optional_empty_parens(&mut self) -> Result<(), ParseError> {
        if self.current_token == Token::OpenParen {
            self.advance();
            if self.current_token != Token::CloseParen {
                let pos = if self.current_pos == 0 {
                    1
                } else {
                    self.current_pos
                };
                return Err(ParseError::new(pos, ParseErrorKind::UnexpectedToken));
            }
            self.advance();
        }
        Ok(())
    }

    fn parse_func_args_expr(
        &mut self,
        arity: usize,
        func: FunctionFn,
        name: String,
    ) -> Result<Expr<'b>, ParseError> {
        if self.current_token != Token::OpenParen {
            let pos = if self.current_pos == 0 {
                1
            } else {
                self.current_pos
            };
            return Err(ParseError::new(pos, ParseErrorKind::UnexpectedToken));
        }

        let mut args = Vec::with_capacity(arity);
        for i in 0..arity {
            self.advance();
            let arg = self.parse_expr()?;
            args.push(arg);

            if i < arity - 1 && self.current_token != Token::Comma {
                let pos = if self.current_pos == 0 {
                    1
                } else {
                    self.current_pos
                };
                return Err(ParseError::new(pos, ParseErrorKind::InvalidArity));
            }
        }

        if self.current_token != Token::CloseParen {
            let pos = if self.current_pos == 0 {
                1
            } else {
                self.current_pos
            };
            return Err(ParseError::new(pos, ParseErrorKind::InvalidArity));
        }

        self.advance();
        Ok(Expr::FunctionCall {
            name,
            func,
            args,
            is_pure: true,
        })
    }

    fn parse_closure_args_expr(
        &mut self,
        arity: usize,
        closure: ClosureFn,
        name: String,
    ) -> Result<Expr<'b>, ParseError> {
        if self.current_token != Token::OpenParen {
            let pos = if self.current_pos == 0 {
                1
            } else {
                self.current_pos
            };
            return Err(ParseError::new(pos, ParseErrorKind::UnexpectedToken));
        }

        let mut args = Vec::with_capacity(arity);
        for i in 0..arity {
            self.advance();
            let arg = self.parse_expr()?;
            args.push(arg);

            if i < arity - 1 && self.current_token != Token::Comma {
                let pos = if self.current_pos == 0 {
                    1
                } else {
                    self.current_pos
                };
                return Err(ParseError::new(pos, ParseErrorKind::InvalidArity));
            }
        }

        if self.current_token != Token::CloseParen {
            let pos = if self.current_pos == 0 {
                1
            } else {
                self.current_pos
            };
            return Err(ParseError::new(pos, ParseErrorKind::InvalidArity));
        }

        self.advance();
        Ok(Expr::ClosureCall {
            name,
            closure,
            args,
            is_pure: false,
        })
    }
}

/// Recursively optimizes AST by folding constant expressions for pure functions.
pub fn optimize<'a>(expr: &mut Expr<'a>) {
    match expr {
        Expr::Constant(_) | Expr::Variable { .. } => {}
        Expr::FunctionCall { args, is_pure, .. } => {
            for arg in args.iter_mut() {
                optimize(arg);
            }
            if *is_pure && args.iter().all(|a| matches!(a, Expr::Constant(_))) {
                let val = eval(expr);
                *expr = Expr::Constant(val);
            }
        }
        Expr::ClosureCall { args, is_pure, .. } => {
            for arg in args.iter_mut() {
                optimize(arg);
            }
            if *is_pure && args.iter().all(|a| matches!(a, Expr::Constant(_))) {
                let val = eval(expr);
                *expr = Expr::Constant(val);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_expressions() {
        let mut parser = Parser::new("1 + 2 * 3", &[]);
        let expr = parser.parse().unwrap();
        assert_eq!(eval(&expr), 7.0);

        let mut parser = Parser::new("(1 + 2) * 3", &[]);
        let expr = parser.parse().unwrap();
        assert_eq!(eval(&expr), 9.0);
    }

    #[test]
    fn test_constant_folding() {
        let mut parser = Parser::new("1 + 2 + 3 + 4", &[]);
        let expr = parser.parse().unwrap();
        assert!(matches!(expr, Expr::Constant(10.0)));
    }

    #[test]
    fn test_builtin_functions() {
        let mut parser = Parser::new("sin(pi / 2)", &[]);
        let expr = parser.parse().unwrap();
        assert!((eval(&expr) - 1.0).abs() < 1e-12);

        let mut parser = Parser::new("atan2(1, 1)", &[]);
        let expr = parser.parse().unwrap();
        assert!((eval(&expr) - (std::f64::consts::PI / 4.0)).abs() < 1e-12);
    }

    #[test]
    fn test_user_variables() {
        let x_val = 5.0;
        let vars = [TeVariable {
            name: "x",
            binding: TeBinding::Ref(&x_val),
        }];
        let mut parser = Parser::new("x * 2 + 1", &vars);
        let expr = parser.parse().unwrap();
        assert_eq!(eval(&expr), 11.0);
    }

    #[test]
    fn test_syntax_errors() {
        let mut parser = Parser::new("1 +", &[]);
        assert!(parser.parse().is_err());

        let mut parser = Parser::new("((1 + 2)", &[]);
        assert!(parser.parse().is_err());
    }
}

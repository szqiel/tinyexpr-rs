//! Tokenizer / Lexer for TinyExpr expressions.

#[derive(Debug, Clone, PartialEq)]
pub enum Token<'a> {
    Number(f64),
    Identifier(&'a str),
    InfixOp(InfixOp),
    OpenParen,
    CloseParen,
    Comma,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfixOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Mod,
}

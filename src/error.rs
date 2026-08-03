//! Error types for TinyExpr parser and evaluation engine.

/// Categorizes the specific kind of parsing failure encountered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseErrorKind {
    /// Unexpected token encountered during parsing.
    UnexpectedToken,
    /// Unclosed or unmatched parenthesis.
    UnclosedParen,
    /// Unknown symbol or identifier.
    UnknownSymbol,
    /// Function called with incorrect number of arguments.
    InvalidArity,
    /// Expression string is empty or contains only whitespace.
    EmptyExpression,
}

impl std::fmt::Display for ParseErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseErrorKind::UnexpectedToken => write!(f, "unexpected token"),
            ParseErrorKind::UnclosedParen => write!(f, "unclosed parenthesis"),
            ParseErrorKind::UnknownSymbol => write!(f, "unknown symbol"),
            ParseErrorKind::InvalidArity => write!(f, "invalid arity"),
            ParseErrorKind::EmptyExpression => write!(f, "empty expression"),
        }
    }
}

/// Represents a parsing error in an expression, containing the position and error kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// 1-based index where parsing failed in the expression string.
    pub position: usize,
    /// The specific kind of parse error.
    pub kind: ParseErrorKind,
}

impl ParseError {
    /// Creates a new `ParseError` at the given 1-based position and error kind.
    pub fn new(position: usize, kind: ParseErrorKind) -> Self {
        Self { position, kind }
    }
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Parse error at position {}: {}",
            self.position, self.kind
        )
    }
}

impl std::error::Error for ParseError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_error_creation() {
        let err = ParseError::new(5, ParseErrorKind::UnexpectedToken);
        assert_eq!(err.position, 5);
        assert_eq!(err.kind, ParseErrorKind::UnexpectedToken);
    }

    #[test]
    fn test_parse_error_display() {
        let cases = vec![
            (
                ParseError::new(1, ParseErrorKind::EmptyExpression),
                "Parse error at position 1: empty expression",
            ),
            (
                ParseError::new(3, ParseErrorKind::UnexpectedToken),
                "Parse error at position 3: unexpected token",
            ),
            (
                ParseError::new(7, ParseErrorKind::UnclosedParen),
                "Parse error at position 7: unclosed parenthesis",
            ),
            (
                ParseError::new(10, ParseErrorKind::UnknownSymbol),
                "Parse error at position 10: unknown symbol",
            ),
            (
                ParseError::new(12, ParseErrorKind::InvalidArity),
                "Parse error at position 12: invalid arity",
            ),
        ];

        for (err, expected_msg) in cases {
            assert_eq!(format!("{err}"), expected_msg);
        }
    }

    #[test]
    fn test_parse_error_trait_impl() {
        let err = ParseError::new(4, ParseErrorKind::UnknownSymbol);
        let error_trait_obj: &dyn std::error::Error = &err;
        assert_eq!(
            error_trait_obj.to_string(),
            "Parse error at position 4: unknown symbol"
        );
    }

    #[test]
    fn test_parse_error_kind_traits() {
        let kind = ParseErrorKind::UnclosedParen;
        let kind_copy = kind;
        assert_eq!(kind, kind_copy);
        assert_eq!(format!("{:?}", kind), "UnclosedParen");
    }
}

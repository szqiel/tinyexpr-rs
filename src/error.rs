//! Error types for TinyExpr parser and evaluation engine.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// 1-based index where error occurred in expression string
    pub position: usize,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Parse error at position {}", self.position)
    }
}

impl std::error::Error for ParseError {}

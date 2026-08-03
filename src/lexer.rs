//! Tokenizer / Lexer for TinyExpr expressions.
//!
//! Port of C `tinyexpr.c` tokenizer (`next_token`, lines 239-303).

#[derive(Debug, Clone, PartialEq)]
pub enum Token<'a> {
    Number(f64),
    Identifier(&'a str),
    InfixOp(InfixOp),
    OpenParen,
    CloseParen,
    Comma,
    End,
    Invalid(char, usize),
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

impl InfixOp {
    /// Returns the ASCII character representation of the infix operator.
    pub fn as_char(&self) -> char {
        match self {
            InfixOp::Add => '+',
            InfixOp::Sub => '-',
            InfixOp::Mul => '*',
            InfixOp::Div => '/',
            InfixOp::Pow => '^',
            InfixOp::Mod => '%',
        }
    }
}

/// Tokenizer struct for parsing expressions into tokens.
#[derive(Debug, Clone)]
pub struct Tokenizer<'a> {
    input: &'a str,
    cursor: usize,
}

/// Type alias matching `Tokenizer`.
pub type Lexer<'a> = Tokenizer<'a>;

impl<'a> Tokenizer<'a> {
    /// Creates a new `Tokenizer` for the given input string.
    pub fn new(input: &'a str) -> Self {
        Self { input, cursor: 0 }
    }

    /// Returns the original input string.
    pub fn input(&self) -> &'a str {
        self.input
    }

    /// Returns the current byte position in the input string.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Peeks at the next token without advancing the cursor.
    pub fn peek_token(&self) -> (Token<'a>, usize) {
        let mut cloned = self.clone();
        cloned.next_token()
    }

    /// Advances and returns the next token along with its 1-based end position.
    ///
    /// The returned `usize` position matches C tinyexpr's `(s.next - s.start)` calculation.
    pub fn next_token(&mut self) -> (Token<'a>, usize) {
        self.skip_whitespace();

        if self.cursor >= self.input.len() {
            return (Token::End, self.cursor);
        }

        let remaining = &self.input[self.cursor..];

        // 1. Try parsing a number (matching C strtod behavior)
        if let Some((val, len)) = parse_number(remaining) {
            self.cursor += len;
            return (Token::Number(val), self.cursor);
        }

        // 2. Try parsing an identifier.  This deliberately matches C `isalpha()`:
        // an underscore may continue an identifier but cannot start one.
        let first_char = remaining.chars().next().unwrap();
        if first_char.is_ascii_alphabetic() {
            let mut len = 0;
            for c in remaining.chars() {
                if c.is_ascii_alphanumeric() || c == '_' {
                    len += c.len_utf8();
                } else {
                    break;
                }
            }
            let ident = &remaining[..len];
            self.cursor += len;
            return (Token::Identifier(ident), self.cursor);
        }

        // 3. Operators, parens, delimiters, or invalid characters
        self.cursor += first_char.len_utf8();
        let tok = match first_char {
            '+' => Token::InfixOp(InfixOp::Add),
            '-' => Token::InfixOp(InfixOp::Sub),
            '*' => Token::InfixOp(InfixOp::Mul),
            '/' => Token::InfixOp(InfixOp::Div),
            '^' => Token::InfixOp(InfixOp::Pow),
            '%' => Token::InfixOp(InfixOp::Mod),
            '(' => Token::OpenParen,
            ')' => Token::CloseParen,
            ',' => Token::Comma,
            c => Token::Invalid(c, self.cursor),
        };

        (tok, self.cursor)
    }

    /// Skips whitespace characters (' ', '\t', '\n', '\r').
    fn skip_whitespace(&mut self) {
        while self.cursor < self.input.len() {
            let b = self.input.as_bytes()[self.cursor];
            if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' {
                self.cursor += 1;
            } else {
                break;
            }
        }
    }

    /// Tokenizes the entire remaining input string into a `Vec<(Token<'a>, usize)>`.
    pub fn tokenize_all(&mut self) -> Vec<(Token<'a>, usize)> {
        let mut tokens = Vec::new();
        loop {
            let tok = self.next_token();
            let is_end = tok.0 == Token::End;
            tokens.push(tok);
            if is_end {
                break;
            }
        }
        tokens
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = (Token<'a>, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let tok = self.next_token();
        if tok.0 == Token::End {
            None
        } else {
            Some(tok)
        }
    }
}

/// Parses number literals matching standard C `strtod` behavior.
/// Returns `Some((parsed_f64, consumed_bytes))` or `None`.
fn parse_number(s: &str) -> Option<(f64, usize)> {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return None;
    }

    // Check for Hexadecimal float / integer literal (0x... or 0X...)
    if s.starts_with("0x") || s.starts_with("0X") {
        let mut i = 2;
        let mut hex_digits_before = 0;
        while i < bytes.len() && bytes[i].is_ascii_hexdigit() {
            i += 1;
            hex_digits_before += 1;
        }

        let mut hex_digits_after = 0;
        if i < bytes.len() && bytes[i] == b'.' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_hexdigit() {
                i += 1;
                hex_digits_after += 1;
            }
        }

        if hex_digits_before + hex_digits_after > 0 {
            // Optional binary exponent: p/P followed by optional sign and decimal digits
            if i < bytes.len() && (bytes[i] == b'p' || bytes[i] == b'P') {
                let mut j = i + 1;
                if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
                    j += 1;
                }
                let mut exp_digits = 0;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                    exp_digits += 1;
                }
                if exp_digits > 0 {
                    i = j;
                }
            }

            let num_str = &s[..i];
            let val = parse_hex_float(num_str);
            return Some((val, i));
        }

        // Just "0x" with no hex digits following -> consume "0" (length 1)
        return Some((0.0, 1));
    }

    // Decimal float parsing
    let mut i = 0;
    let mut digits_before = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        digits_before += 1;
    }

    let mut digits_after = 0;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            digits_after += 1;
        }
    }

    // Must have at least one digit total
    if digits_before + digits_after == 0 {
        return None;
    }

    // Optional exponent: e/E followed by optional sign and decimal digits
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let mut exp_digits = 0;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
            exp_digits += 1;
        }
        if exp_digits > 0 {
            i = j;
        }
    }

    let num_str = &s[..i];
    if let Ok(val) = num_str.parse::<f64>() {
        Some((val, i))
    } else {
        None
    }
}

/// Helper function to convert a C-style hex float literal (e.g. "0x10", "0x1.8p3") to f64.
fn parse_hex_float(s: &str) -> f64 {
    let body = if s.starts_with("0x") || s.starts_with("0X") {
        &s[2..]
    } else {
        s
    };

    let (main_str, exp_str) = if let Some(p_pos) = body.find(['p', 'P']) {
        (&body[..p_pos], Some(&body[p_pos + 1..]))
    } else {
        (body, None)
    };

    let exp: i32 = exp_str.and_then(|e| e.parse().ok()).unwrap_or(0);

    let (int_str, frac_str) = if let Some(dot_pos) = main_str.find('.') {
        (&main_str[..dot_pos], Some(&main_str[dot_pos + 1..]))
    } else {
        (main_str, None)
    };

    let mut val = 0.0f64;
    for c in int_str.chars() {
        if let Some(digit) = c.to_digit(16) {
            val = val * 16.0 + digit as f64;
        }
    }

    if let Some(frac) = frac_str {
        let mut base = 1.0 / 16.0;
        for c in frac.chars() {
            if let Some(digit) = c.to_digit(16) {
                val += digit as f64 * base;
                base /= 16.0;
            }
        }
    }

    if exp != 0 {
        val * 2.0f64.powi(exp)
    } else {
        val
    }
}

#[cfg(test)]
#[allow(clippy::approx_constant)]
mod tests {
    use super::*;

    #[test]
    fn test_number_tokens() {
        let mut tokenizer = Tokenizer::new("123 3.14 .5 5. 0");
        assert_eq!(tokenizer.next_token(), (Token::Number(123.0), 3));
        assert_eq!(tokenizer.next_token(), (Token::Number(3.14), 8));
        assert_eq!(tokenizer.next_token(), (Token::Number(0.5), 11));
        assert_eq!(tokenizer.next_token(), (Token::Number(5.0), 14));
        assert_eq!(tokenizer.next_token(), (Token::Number(0.0), 16));
        assert_eq!(tokenizer.next_token(), (Token::End, 16));
    }

    #[test]
    fn test_scientific_notation() {
        let mut tokenizer = Tokenizer::new("1e3 1.0e-5 5e-5 1.e2 2E+3");
        assert_eq!(tokenizer.next_token(), (Token::Number(1000.0), 3));
        assert_eq!(tokenizer.next_token(), (Token::Number(1.0e-5), 10));
        assert_eq!(tokenizer.next_token(), (Token::Number(5e-5), 15));
        assert_eq!(tokenizer.next_token(), (Token::Number(100.0), 20));
        assert_eq!(tokenizer.next_token(), (Token::Number(2000.0), 25));
        assert_eq!(tokenizer.next_token(), (Token::End, 25));
    }

    #[test]
    fn test_hex_literals() {
        let mut tokenizer = Tokenizer::new("0x10 0x1.8p3 0x.8 0XFF");
        assert_eq!(tokenizer.next_token(), (Token::Number(16.0), 4));
        assert_eq!(tokenizer.next_token(), (Token::Number(12.0), 12));
        assert_eq!(tokenizer.next_token(), (Token::Number(0.5), 17));
        assert_eq!(tokenizer.next_token(), (Token::Number(255.0), 22));
        assert_eq!(tokenizer.next_token(), (Token::End, 22));
    }

    #[test]
    fn test_identifier_tokens() {
        let mut tokenizer = Tokenizer::new("pi e sin atan2 my_var_1 _foo var_2_bar");
        assert_eq!(tokenizer.next_token(), (Token::Identifier("pi"), 2));
        assert_eq!(tokenizer.next_token(), (Token::Identifier("e"), 4));
        assert_eq!(tokenizer.next_token(), (Token::Identifier("sin"), 8));
        assert_eq!(tokenizer.next_token(), (Token::Identifier("atan2"), 14));
        assert_eq!(tokenizer.next_token(), (Token::Identifier("my_var_1"), 23));
        assert_eq!(tokenizer.next_token(), (Token::Invalid('_', 25), 25));
        assert_eq!(tokenizer.next_token(), (Token::Identifier("foo"), 28));
        assert_eq!(tokenizer.next_token(), (Token::Identifier("var_2_bar"), 38));
        assert_eq!(tokenizer.next_token(), (Token::End, 38));
    }

    #[test]
    fn test_infix_operators() {
        let mut tokenizer = Tokenizer::new("+ - * / ^ %");
        assert_eq!(tokenizer.next_token(), (Token::InfixOp(InfixOp::Add), 1));
        assert_eq!(tokenizer.next_token(), (Token::InfixOp(InfixOp::Sub), 3));
        assert_eq!(tokenizer.next_token(), (Token::InfixOp(InfixOp::Mul), 5));
        assert_eq!(tokenizer.next_token(), (Token::InfixOp(InfixOp::Div), 7));
        assert_eq!(tokenizer.next_token(), (Token::InfixOp(InfixOp::Pow), 9));
        assert_eq!(tokenizer.next_token(), (Token::InfixOp(InfixOp::Mod), 11));
        assert_eq!(tokenizer.next_token(), (Token::End, 11));
    }

    #[test]
    fn test_delimiters() {
        let mut tokenizer = Tokenizer::new("( , )");
        assert_eq!(tokenizer.next_token(), (Token::OpenParen, 1));
        assert_eq!(tokenizer.next_token(), (Token::Comma, 3));
        assert_eq!(tokenizer.next_token(), (Token::CloseParen, 5));
        assert_eq!(tokenizer.next_token(), (Token::End, 5));
    }

    #[test]
    fn test_whitespace_handling() {
        let mut tokenizer = Tokenizer::new(" \t\n\r 123 \t + \n sin(x) ");
        assert_eq!(tokenizer.next_token(), (Token::Number(123.0), 8));
        assert_eq!(tokenizer.next_token(), (Token::InfixOp(InfixOp::Add), 12));
        assert_eq!(tokenizer.next_token(), (Token::Identifier("sin"), 18));
        assert_eq!(tokenizer.next_token(), (Token::OpenParen, 19));
        assert_eq!(tokenizer.next_token(), (Token::Identifier("x"), 20));
        assert_eq!(tokenizer.next_token(), (Token::CloseParen, 21));
        assert_eq!(tokenizer.next_token(), (Token::End, 22));
    }

    #[test]
    fn test_position_tracking() {
        let mut tokenizer = Tokenizer::new("1 + 2");
        assert_eq!(tokenizer.next_token(), (Token::Number(1.0), 1));
        assert_eq!(tokenizer.next_token(), (Token::InfixOp(InfixOp::Add), 3));
        assert_eq!(tokenizer.next_token(), (Token::Number(2.0), 5));
        assert_eq!(tokenizer.next_token(), (Token::End, 5));
    }

    #[test]
    fn test_invalid_characters() {
        let mut tokenizer = Tokenizer::new("1 @ 2 . $");
        assert_eq!(tokenizer.next_token(), (Token::Number(1.0), 1));
        assert_eq!(tokenizer.next_token(), (Token::Invalid('@', 3), 3));
        assert_eq!(tokenizer.next_token(), (Token::Number(2.0), 5));
        assert_eq!(tokenizer.next_token(), (Token::Invalid('.', 7), 7));
        assert_eq!(tokenizer.next_token(), (Token::Invalid('$', 9), 9));
        assert_eq!(tokenizer.next_token(), (Token::End, 9));
    }

    #[test]
    fn test_complex_expression() {
        let tokenizer = Tokenizer::new("atan2(y, x) + sin(0.5) * pi / e");
        let tokens: Vec<_> = tokenizer.collect();
        let expected = vec![
            (Token::Identifier("atan2"), 5),
            (Token::OpenParen, 6),
            (Token::Identifier("y"), 7),
            (Token::Comma, 8),
            (Token::Identifier("x"), 10),
            (Token::CloseParen, 11),
            (Token::InfixOp(InfixOp::Add), 13),
            (Token::Identifier("sin"), 17),
            (Token::OpenParen, 18),
            (Token::Number(0.5), 21),
            (Token::CloseParen, 22),
            (Token::InfixOp(InfixOp::Mul), 24),
            (Token::Identifier("pi"), 27),
            (Token::InfixOp(InfixOp::Div), 29),
            (Token::Identifier("e"), 31),
        ];
        assert_eq!(tokens, expected);
    }

    #[test]
    fn test_peek_and_iterator() {
        let mut tokenizer = Tokenizer::new("x + 1");
        assert_eq!(tokenizer.peek_token(), (Token::Identifier("x"), 1));
        assert_eq!(tokenizer.next_token(), (Token::Identifier("x"), 1));
        assert_eq!(tokenizer.peek_token(), (Token::InfixOp(InfixOp::Add), 3));
        assert_eq!(tokenizer.next_token(), (Token::InfixOp(InfixOp::Add), 3));
        assert_eq!(tokenizer.next_token(), (Token::Number(1.0), 5));
        assert_eq!(tokenizer.next_token(), (Token::End, 5));
    }
}

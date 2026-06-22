use crate::compiler::lexer::token::Token;

/// A half-open-ish source range: the start position (`line`/`column`) through the
/// end position (`end_line`/`end_column`). Storing an explicit end (rather than a
/// single-line length) lets a span cover multiple lines, which Program- and
/// Section-level spans require.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

impl Span {
    pub fn new(line: usize, column: usize, end_line: usize, end_column: usize) -> Span {
        Span { line, column, end_line, end_column }
    }

    /// A zero/placeholder span (used before anything has been consumed).
    pub fn empty() -> Span {
        Span::new(0, 0, 0, 0)
    }

    /// Span covering a single token: from its position to one past its lexeme.
    pub fn from_token(t: &Token) -> Span {
        Span::new(t.line, t.column, t.line, t.column + t.lexeme.len())
    }

    /// Widen this span to reach the end of `end`, producing a span that covers
    /// `self`'s start through `end`'s end. Works across lines.
    pub fn join(self, end: Span) -> Span {
        Span::new(self.line, self.column, end.end_line, end.end_column)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Token<'a> {
    // Keywords
    Select,
    From,
    Where,
    Insert,
    Into,
    Values,
    Create,
    Table,
    View,
    Int,
    Text,
    Boolean,
    And,
    Or,
    Null,

    // Identifiers & Literals (Zero-Copy!)
    Identifier(&'a str),
    NumericLiteral(&'a str),
    BooleanLiteral(&'a str),
    StringLiteral(&'a str),

    // Symbols & Operators
    Comma,
    Semicolon,
    LeftParen,
    RightParen,
    Equals,
    NotEquals,
    GreaterThan,
    LessThan,
    GreaterThanOrEqual,
    LessThanOrEqual,

    // End of Input
    EOF,
}

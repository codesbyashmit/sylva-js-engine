use crate::diagnostics::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct Token<'a> {
    pub kind: TokenKind<'a>,
    pub span: Span,
}

impl<'a> Token<'a> {
    pub fn new(kind: TokenKind<'a>, span: Span) -> Self {
        Self { kind, span }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind<'a> {
    Identifier(&'a str),
    Number(f64),
    String(&'a str),
    True,
    False,
    Null,
    Let,
    Const,
    Var,
    Function,
    Return,
    If,
    Else,
    While,
    For,
    Plus,          // +
    Minus,         // -
    Star,          // *
    Slash,         // /
    Percent,       // %
    Assign,        // =
    Eq,            // ==
    StrictEq,      // ===
    NotEq,         // !=
    StrictNotEq,   // !==
    Bang,          // !
    Lt,            // <
    LtEq,          // <=
    Gt,            // >
    GtEq,          // >=
    And,           // &&
    Or,            // ||
    Arrow,         // =>
    LParen,        // (
    RParen,        // )
    LBrace,        // {
    RBrace,        // }
    LBracket,      // [
    RBracket,      // ]
    Comma,         // ,
    Dot,           // .
    Colon,         // :
    Semicolon,     // ;
    Eof,
    Illegal(char),
}
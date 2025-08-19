use logos::{Lexer, Logos};



#[derive(Logos, Debug, Clone, PartialEq, Eq)]
#[logos(skip r"[ \t\r\n\f]+")]
pub enum Token<'src>{

    #[token("enum")]
    Enum,
    #[token("struct")]
    Struct,
    #[token("union")]
    Union,
    #[token("effect")]
    Effect,
    #[token("causes")]
    Causes,

    #[token("fn")]
    Fn,
    #[token("return")]
    Return,
    #[token("with")]
    With,
    #[token("when")]
    When,

    #[token("for")]
    For,
    #[token("if")]
    If,
    #[token("let")]
    Let,

    /// (
    #[token("(")]
    ParenOpen,
    /// )
    #[token(")")]
    ParenClose,
    /// {
    #[token("{")]
    BraceOpen,
    /// }
    #[token("}")]
    BraceClose,
    /// [
    #[token("[")]
    BracketOpen,
    /// ]
    #[token("]")]
    BracketClose,
    /// <
    #[token("<")]
    AngledOpen,
    /// >
    #[token(">")]
    AngledClose,


    #[token("=")]
    Equals,
    #[token(".")]
    Dot,
    #[token(";")]
    Sep,

    #[token("|")]
    Bar,
    #[token("&")]
    Ampersand,

    #[token("-")]
    Minus,
    #[token("+")]
    Plus,
    #[token("*")]
    Star,
    #[token("/")]
    Slash,
    #[token(",")]
    Comma,
    #[token(":")]
    DoublePoint,
    #[token("#")]
    Hashtag,
    #[token("!")]
    Explanation,
    #[token("?")]
    Question,

    #[regex("//[^\n]*", priority=10)]
    Comment,
    #[regex("/\\*(?:[^*]|\\*[^/])*\\*/")]
    MultilineComment,

    #[regex("[a-zA-Z0-9_]+", priority=0)]
    IdentOrLiteral(&'src str),
    #[regex("\"[^\"]*\"")]
    StringLiteral(&'src str),
    Error
}

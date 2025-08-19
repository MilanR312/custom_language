use chumsky::select;

use crate::{lexer::tokens::Token, ParserInput, ParserOutput};




#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ident {
    name: String
}
impl Ident {
    pub fn new(a: &str) -> Self {
        Self {
            name: a.to_owned()
        }
    }
}

pub fn ident_parser<'tokens, 'src: 'tokens, I>(
) -> impl ParserOutput<'tokens, 'src, I, Ident>
where I: ParserInput<'tokens, 'src> {
    select! {
        Token::IdentOrLiteral(x) => Ident {
            name: x.to_owned()
        }
    }
}
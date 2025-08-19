use chumsky::{input::{Input, Stream}, span::SimpleSpan};
use logos::Logos;

use crate::{lexer::tokens::Token, ParserInput};

mod function;
mod ident;
mod effect;

pub fn get_text_toks<'tokens, 'src: 'tokens>(text: &'src str) -> impl ParserInput<'tokens, 'src> {
    let tokens = Token::lexer(text).spanned()
        .map(|(tok, span)| match tok {
            Ok(tok) => (tok, span.into()),
            Err(()) => (Token::Error, span.into())
        });
    Stream::from_iter(tokens)
        .map((0..text.len()).into(), |(t, s): (_, _)| (t,s))
}
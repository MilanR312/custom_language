use std::{fs::File, io::Read};

use chumsky::{error::Rich, extra, input::{Input, Stream, ValueInput}, prelude::todo, span::SimpleSpan, Parser};
use logos::Logos;

use crate::lexer::tokens::Token;




mod parser;
mod lexer;

pub trait ParserInput<'tokens, 'src: 'tokens>: ValueInput<'tokens, Token = Token<'src>, Span = SimpleSpan> {
}
impl<'tokens, 'src: 'tokens, T> ParserInput<'tokens, 'src> for T 
where T: ValueInput<'tokens, Token = Token<'src>, Span = SimpleSpan>{}


pub trait ParserOutput<'tokens, 'src: 'tokens, I, O>: Parser<'tokens, I, O, extra::Err<Rich<'tokens, Token<'src>>>> + Clone
where I: ParserInput<'tokens, 'src>
{
}
impl<'tokens, 'src: 'tokens, I, O, T> ParserOutput<'tokens, 'src, I, O> for T 
where T: Parser<'tokens, I, O, extra::Err<Rich<'tokens, Token<'src>>>> + Clone,
    I: ParserInput<'tokens, 'src>
{}


fn temp_parser2<'tokens, 'src: 'tokens, I>() -> impl ParserOutput<'tokens, 'src, I, ()>
where I: ParserInput<'tokens, 'src>
{
    todo()
}

fn temp_parser<'tokens, 'src : 'tokens, I>(
) -> impl Parser<'tokens, I, (), extra::Err<Rich<'tokens, Token<'src>>>>
    where I: ValueInput<'tokens, Token = Token<'src>, Span = SimpleSpan>
{
    todo()
}


fn main() {
    let mut file = File::open("code/main.l").unwrap();

    let mut content = String::new();
    file.read_to_string(&mut content).unwrap();

    let tokens = Token::lexer(&content).spanned()
        .map(|(tok, span)| match tok {
            Ok(tok) => (tok, span.into()),
            Err(()) => (Token::Error, span.into())
        });
    let token_stream = Stream::from_iter(tokens)
        .map((0..content.len()).into(), |(t, s): (_, _)| (t,s));
    temp_parser2().parse(token_stream);
}

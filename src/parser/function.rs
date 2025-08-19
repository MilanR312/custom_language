use chumsky::{prelude::*, text::ident};

use crate::{lexer::tokens::Token, parser::{effect::{effect_list_parser, Effect}, ident::{ident_parser, Ident}}, ParserInput, ParserOutput};


#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Arg {
    name: Ident,
    r#type: Ident
}
pub fn arg_parser<'tokens, 'src: 'tokens, I>(
) -> impl ParserOutput<'tokens, 'src, I, Arg> 
where I: ParserInput<'tokens, 'src>  {
    ident_parser().then_ignore(just(Token::DoublePoint)).then(ident_parser())
        .map(|(a,b)| {
            Arg {
                name: a,
                r#type: b
            }
        })
}

pub fn comptime_args<'tokens, 'src: 'tokens, I>(
) -> impl ParserOutput<'tokens, 'src, I, Vec<Arg>> 
where I: ParserInput<'tokens, 'src>  {
    arg_parser().separated_by(just(Token::Comma))
        .allow_trailing()
        .collect()
        .delimited_by(just(Token::AngledOpen), just(Token::AngledClose))
        .or_not().map(|x| x.unwrap_or_default())
}
pub fn runtime_args<'tokens, 'src: 'tokens, I>(
) -> impl ParserOutput<'tokens, 'src, I, Vec<Arg>> 
where I: ParserInput<'tokens, 'src>  {
    arg_parser().separated_by(just(Token::Comma))
        .allow_trailing()
        .collect()
        .delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
        .or_not().map(|x| x.unwrap_or_default())
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Function {
    effects: Vec<Effect>,
    name: Ident,
    comptime_args: Vec<Arg>,
    runtime_args: Vec<Arg>
}

pub fn function_parser<'tokens, 'src: 'tokens, I>(
) -> impl ParserOutput<'tokens, 'src, I, Function> 
where I: ParserInput<'tokens, 'src>  {
    effect_list_parser()
        .then_ignore(just(Token::Fn))
        .then(ident_parser())
        .then(comptime_args())
        .then(runtime_args())
        .map(|(((e, name), ca), ra)| {
            Function {
                effects: e,
                name: name.to_owned(),
                comptime_args: ca,
                runtime_args: ra
            }
        })
}


#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use crate::parser::{function::function_parser, get_text_toks};

    #[test]
    fn function_sig(){
        let parser = function_parser();
        assert!(parser.parse(get_text_toks("async fn foo()")).has_output());
        assert!(parser.parse(get_text_toks("[!async] fn foo()")).has_output());
        assert!(parser.parse(get_text_toks("[async, io] fn foo()")).has_output());
        parser.parse(get_text_toks("fn foo<T: type, N: usize>(item: int)")).unwrap();
    }

}
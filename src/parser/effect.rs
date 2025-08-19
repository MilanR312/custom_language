use chumsky::{prelude::*, text::ident};

use crate::{lexer::tokens::Token, parser::ident::{ident_parser, Ident}, ParserInput, ParserOutput};


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectType{
    /// effect is added to an item [effect]
    Added,
    /// effect is optional to an item [?effect]
    Optional,
    /// effect may not be added to an item [!effect]
    /// 
    /// this means the item may still be used in a context where effect exists. it just means the effect will not be transfered to the item
    Removed
}
pub fn effect_type_parser<'src: 'tokens, 'tokens, I>(
) -> impl ParserOutput<'tokens, 'src, I, EffectType> 
where I: ParserInput<'tokens, 'src>
{
    choice((
        just(Token::Question).to(EffectType::Optional),
        just(Token::Explanation).to(EffectType::Removed)
    )).or_not()
        .map(|x| x.unwrap_or(EffectType::Added))
}


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effect{
    name: Ident,
    etype: EffectType
}
pub fn effect_parser<'tokens, 'src: 'tokens, I>(
) -> impl ParserOutput<'tokens, 'src, I, Effect> 
where I: ParserInput<'tokens, 'src> {
    effect_type_parser().then(ident_parser())
        .map(|(a,b)| {
            Effect {
                etype: a,
                name: b.to_owned()
            }
        })
}


pub fn effect_list_parser<'tokens, 'src: 'tokens, I>(
) -> impl ParserOutput<'tokens, 'src, I, Vec<Effect>> 
where I: ParserInput<'tokens, 'src> {
    let multi_list = effect_parser()
        .separated_by(just(Token::Comma))
        .allow_trailing()
        .collect()
        .delimited_by(just(Token::BracketOpen), just(Token::BracketClose));

    let single_list = effect_parser().map(|x| vec![x]);
    choice((
        multi_list,
        single_list
    )).or_not().map(|x| x.unwrap_or_default())
}



#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use crate::parser::{effect::{effect_list_parser, effect_parser, Effect, EffectType}, get_text_toks, ident::Ident};

    #[test]
    fn single_effect(){
        let parser = effect_parser();
        assert_eq!(parser.parse(get_text_toks("async")).unwrap(), Effect{etype: EffectType::Added, name: Ident::new("async")} );
        assert_eq!(parser.parse(get_text_toks("?async")).unwrap(), Effect{etype: EffectType::Optional, name: Ident::new("async")} );
        assert_eq!(parser.parse(get_text_toks("! async")).unwrap(), Effect{etype: EffectType::Removed, name: Ident::new("async")} );

    }
    #[test]
    fn multi_effect(){
        let parser = effect_list_parser();
        assert!(parser.parse(get_text_toks("mut")).has_output());
        assert!(parser.parse(get_text_toks("[mut]")).has_output());
        assert!(parser.parse(get_text_toks("[async, io]")).has_output());
        assert!(parser.parse(get_text_toks("[async, io, ]")).has_output());
        assert!(parser.parse(get_text_toks("[]")).has_output());
        assert!(parser.parse(get_text_toks("")).has_output());
    }
}


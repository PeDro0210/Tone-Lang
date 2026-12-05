use tone_lang::frontend::FrontendError;
use tone_lang::frontend::parser::TokenRequest;
use tone_lang::frontend::{LoopToken, PrimitiveToken, Token, parser::Parser};

fn parse_call(tkns: Vec<Token>) -> Result<(), FrontendError> {
    use tone_lang::frontend::ParserStatus;
    let mut tkns = tkns.into_iter().peekable();
    let mut tkn = tkns.next().unwrap();
    let mut parser = Parser::new();

    loop {
        match parser.parse_tkn(&tkn) {
            Ok(ret) => {
                if ret.next_symbol == TokenRequest::Yes {
                    tkn = match tkns.next() {
                        Some(tkn) => tkn,
                        None => Token::EOF,
                    };
                }

                if ret.parser_status == ParserStatus::Acc {
                    break;
                }
            }
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

#[test]
fn parsing_one_symbol() -> Result<(), FrontendError> {
    let tkns = vec![
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::Empty, // use as a joker
    ];

    parse_call(tkns)
}

#[test]
fn parsing_multiple() -> Result<(), FrontendError> {
    let tkns = vec![
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::PrimitiveTokens(PrimitiveToken::DecrementCell),
        Token::PrimitiveTokens(PrimitiveToken::DecrementPointer),
        Token::PrimitiveTokens(PrimitiveToken::IncrementPointer),
        Token::PrimitiveTokens(PrimitiveToken::PrintVal),
        Token::Empty, // use as a joker
    ];

    parse_call(tkns)
}

#[test]
fn parsing_loop() -> Result<(), FrontendError> {
    let tkns = vec![
        Token::LoopTokens(LoopToken::LoopInit),
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::Empty, // use as a joker
        Token::LoopTokens(LoopToken::LoopEnd),
        Token::Empty, // use as a joker
    ];

    parse_call(tkns)
}

#[test]
fn parsing_nested() -> Result<(), FrontendError> {
    let tkns = vec![
        Token::LoopTokens(LoopToken::LoopInit),
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::LoopTokens(LoopToken::LoopInit),
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::Empty, // use as a joker
        Token::LoopTokens(LoopToken::LoopEnd),
        Token::Empty, // use as a joker
        Token::LoopTokens(LoopToken::LoopEnd),
        Token::Empty, // use as a joker
    ];

    parse_call(tkns)
}

#[test]
fn one_with_mistake() -> Result<(), ()> {
    let tkns = vec![
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::LoopTokens(LoopToken::LoopInit),
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::LoopTokens(LoopToken::LoopEnd),
        Token::Empty, // use as a joker
        Token::LoopTokens(LoopToken::LoopEnd),
        Token::Empty, // use as a joker
    ];

    match parse_call(tkns) {
        Err(_) => {
            return Ok(());
        }
        Ok(_) => {
            return Err(());
        }
    }
}

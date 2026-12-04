use tone_lang::frontend::FrontendError;
use tone_lang::frontend::parser::TokenRequest;
use tone_lang::frontend::{LoopToken, PrimitiveToken, Token, parser::Parser};

#[test]
fn parsing_test_1() -> Result<(), FrontendError> {
    use tone_lang::frontend::ParserStatus;

    let mut tkns = [
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::Empty,
    ]
    .into_iter()
    .peekable();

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

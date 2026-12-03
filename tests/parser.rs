use tone_lang::frontend::FrontendError;
use tone_lang::frontend::{LoopToken, PrimitiveToken, Token, parser::Parser};

//#[test]
//fn parsing_test_1() -> Result<(), FrontendError> {
//    use tone_lang::frontend::ParserStatus;
//
//    let mut tkns = [
//        // increment by 13 the first cell, for counter
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        //
//        Token::LoopTokens(LoopToken::LoopInit),
//        // we move one for the value we gonna print
//        Token::PrimitiveTokens(PrimitiveToken::IncrementPointer),
//        // we start adding 5 by 5 till reaching 65
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
//        Token::PrimitiveTokens(PrimitiveToken::DecrementPointer),
//        // we go back one and reduce the loop till 13 iterations are gone
//        Token::PrimitiveTokens(PrimitiveToken::DecrementCell),
//        // we do the final shifting
//        Token::PrimitiveTokens(PrimitiveToken::IncrementPointer),
//        // and we show the ascii
//        Token::PrimitiveTokens(PrimitiveToken::PrintVal),
//    ]
//    .into_iter()
//    .peekable();
//
//    let mut tkn = tkns.peek().unwrap().clone();
//    let mut parser = Parser::new();
//
//    while parser.parse_tkn(&tkn)? == ParserStatus::KeepParsing {
//        tkn = match tkns.next() {
//            Some(tkn) => tkn,
//            None => return Ok(()),
//        };
//    }
//
//    if parser.parse_tkn(&tkn)? != ParserStatus::Acc {
//        return Err(FrontendError::ParsingError);
//    }
//
//    Ok(())
//}

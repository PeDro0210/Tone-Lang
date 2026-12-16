use std::{error::Error, fs::File};

use clap::Parser as ClapParser;
use dasp_rs::pitch::TuningError;
use tone_lang::{
    Args,
    frontend::{
        FrontendError, ParserStatus, ParsingError, Token,
        lexer::Lexer,
        parser::{Parser, TokenRequest},
        parsing::parse_mp3_to_frecuency_array,
    },
};

fn main() -> Result<(), FrontendError> {
    // need something for first grabing the audio notes and then passing it to the lexer (the syntax
    // analysis won't be that complex as checking strings)
    // Will construct the dfa and the parser burnt for just going faster

    // turn audio file in to num array

    // do frontend loop for passing lexeme through lexeme

    // then backend transform

    let args = Args::parse();

    let lexemes = match parse_mp3_to_frecuency_array(&args.src_code_path) {
        Ok(val) => val,
        Err(_) => return Err(FrontendError::Parsing(ParsingError::DaspRsTunningError)),
    };

    let mut lexer = Lexer::new(lexemes);
    let mut tkn: Token;
    let mut parser = Parser::new();

    loop {
        if let Ok(tkn_unwrapped) = lexer.get_next_tkn() {
            tkn = tkn_unwrapped;
            break;
        }
    }

    loop {
        match parser.parse_tkn(&tkn) {
            Ok(ret) => {
                if ret.next_symbol == TokenRequest::Yes {
                    loop {
                        tkn = match lexer.get_next_tkn() {
                            Ok(val) => val,
                            Err(_) => {
                                break;
                            }
                        };
                    }
                }
                if ret.parser_status == ParserStatus::Acc {
                    break;
                }
            }
            Err(err) => {
                return Err(err);
            }
        }
    }

    Ok(())
}

use std::{error::Error, fs::File};

use clap::Parser as ClapParser;
use tone_lang::{
    Args,
    frontend::{
        FrontendError, ParserStatus, Token, lexer::Lexer, parser::Parser,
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

    let mut lexer = Lexer::new(parse_mp3_to_frecuency_array(&args.src_code_path));
    let mut parser = Parser::new();

    let mut tkn = lexer.get_tkn()?;

    while parser.parse_tkn(&tkn)? == ParserStatus::KeepParsing {
        tkn = lexer.get_next_tkn()?;
    }

    Ok(())
}

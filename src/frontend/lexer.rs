use std::iter::Peekable;

use crate::frontend::{FrontendError, Token, parsing::SrcCodeIter};

pub struct Lexer {
    src_code_iter: Peekable<SrcCodeIter>,
}

/// The lexer is pretty straigth foward, cause' the language is compose just by the characters in
/// the alphabet, so we don't need to see combinations betwen them and give them meaning
impl Lexer {
    /// Initialize lexer struct
    pub fn new(src_code_iter: SrcCodeIter) -> Self {
        Lexer {
            src_code_iter: src_code_iter.peekable(),
        }
    }

    fn match_tkn(lexeme: u32) -> Result<Token, FrontendError> {
        return match lexeme {
            261 => Ok(Token::IncrementPointer),
            294 => Ok(Token::DecrementPointer),
            329 => Ok(Token::IncrementCell),
            349 => Ok(Token::DecrementCell),
            392 => Ok(Token::LoopInit),
            440 => Ok(Token::LoopEnd),
            493 => Ok(Token::PrintVal),
            _ => Err(FrontendError::NotRecognizedLexeme(lexeme)),
        };
    }

    /// get's the actual token for the lexeme corresponding
    pub fn get_tkn(&mut self) -> Result<Token, FrontendError> {
        if let Some(lexeme) = self.src_code_iter.peek() {
            return Lexer::match_tkn(*lexeme);
        }
        Err(FrontendError::SrcCodeIndexOutOfBounds)
    }
    /// get's the next token for the lexeme corresponding
    pub fn get_next_tkn(&mut self) -> Result<Token, FrontendError> {
        loop {
            if let Some(lexeme) = self.src_code_iter.next() {
                return Lexer::match_tkn(lexeme);
            }

            return Err(FrontendError::SrcCodeIndexOutOfBounds);
        }
    }
}

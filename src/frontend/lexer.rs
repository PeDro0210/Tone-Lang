use std::iter::Peekable;

use crate::frontend::{
    DECREMENT_CELL_FZ, DECREMENT_POINTER_FZ, FrontendError, INCREMENT_CELL_FZ,
    INCREMENT_POINTER_FZ, LOOP_END_FZ, LOOP_INIT_FZ, LoopToken, PRINT_VAL_FZ, PrimitiveToken,
    Token,
    parsing::{EOF_VAL, SrcCodeIter},
};

pub struct Lexer {
    src_code_iter: Peekable<SrcCodeIter>,
    lookahed_token: Option<Token>,
}

/// The lexer is pretty straigth foward, cause' the language is compose just by the characters in
/// the alphabet, so we don't need to see combinations betwen them and give them meaning
impl Lexer {
    /// Initialize lexer struct
    pub fn new(src_code_iter: SrcCodeIter) -> Self {
        Lexer {
            src_code_iter: src_code_iter.peekable(),
            lookahed_token: None,
        }
    }

    fn match_tkn(lexeme: u32) -> Result<Token, FrontendError> {
        return match lexeme {
            INCREMENT_CELL_FZ => Ok(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
            DECREMENT_CELL_FZ => Ok(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
            DECREMENT_POINTER_FZ => Ok(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
            INCREMENT_POINTER_FZ => Ok(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
            LOOP_INIT_FZ => Ok(Token::LoopTokens(LoopToken::LoopInit)),
            LOOP_END_FZ => Ok(Token::LoopTokens(LoopToken::LoopEnd)),
            PRINT_VAL_FZ => Ok(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
            EOF_VAL => Ok(Token::EOF),
            _ => Err(FrontendError::NotRecognizedLexeme(lexeme)),
        };
    }

    /// get's the actual token for the lexeme corresponding
    pub fn get_tkn(&mut self) -> Result<Token, FrontendError> {
        if let Some(look_ahead) = self.lookahed_token {
            self.lookahed_token = None;
            return Ok(look_ahead);
        }

        if let Some(lexeme) = self.src_code_iter.peek() {
            let tkn = Lexer::match_tkn(*lexeme)?;

            if tkn == Token::LoopTokens(LoopToken::LoopEnd) || tkn == Token::EOF {
                self.lookahed_token = Some(tkn);
                return Ok(Token::Empty);
            }

            return Ok(tkn);
        }
        Err(FrontendError::SrcCodeIndexOutOfBounds)
    }
    /// get's the next token for the lexeme corresponding
    pub fn get_next_tkn(&mut self) -> Result<Token, FrontendError> {
        if let Some(look_ahead) = self.lookahed_token {
            self.lookahed_token = None;
            return Ok(look_ahead);
        }

        if let Some(lexeme) = self.src_code_iter.next() {
            let tkn = Lexer::match_tkn(lexeme)?;

            if tkn == Token::LoopTokens(LoopToken::LoopEnd) || tkn == Token::EOF {
                self.lookahed_token = Some(tkn);
                return Ok(Token::Empty);
            }

            return Ok(tkn);
        }

        return Err(FrontendError::SrcCodeIndexOutOfBounds);
    }
}

pub mod lexer;
pub mod parser;
pub mod parsing;

use std::{collections::HashMap, fmt::Debug, sync::LazyLock};

use dasp_rs::pitch::TuningError;

pub const LEXEME_SPACE_FZ: u32 = 522;

pub const INCREMENT_CELL_FZ: u32 = 329;
pub const DECREMENT_CELL_FZ: u32 = 349;
pub const DECREMENT_POINTER_FZ: u32 = 294;
pub const INCREMENT_POINTER_FZ: u32 = 261;
pub const LOOP_INIT_FZ: u32 = 392;
pub const LOOP_END_FZ: u32 = 440;
pub const PRINT_VAL_FZ: u32 = 493;

pub const EMPTY_INITIAL_VAL: u32 = u32::MAX - 1;

// just a number that can't be reach through the states
pub const ACC: usize = 255;
pub const NOT_VALID_STATE: usize = 256;

// shifts
pub const INITIAL_STATE: usize = 0;

#[derive(Debug, Clone, Eq, Hash, PartialEq, Copy)]
pub enum PrimitiveToken {
    IncrementPointer,
    DecrementPointer,
    IncrementCell,
    DecrementCell,
    PrintVal,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq, Copy)]
pub enum LoopToken {
    LoopInit,
    LoopEnd,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq, Copy)]
pub enum Token {
    PrimitiveTokens(PrimitiveToken),
    LoopTokens(LoopToken),
    Empty,
    EOF,
}

// all this for cdd
impl From<Token> for Syms {
    fn from(value: Token) -> Self {
        match value {
            Token::PrimitiveTokens(tkn) => match tkn {
                PrimitiveToken::IncrementPointer => {
                    Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer))
                }
                PrimitiveToken::DecrementPointer => {
                    Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer))
                }
                PrimitiveToken::IncrementCell => {
                    Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell))
                }
                PrimitiveToken::DecrementCell => {
                    Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell))
                }
                PrimitiveToken::PrintVal => {
                    Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal))
                }
            },
            Token::LoopTokens(tkn) => match tkn {
                LoopToken::LoopInit => Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)),
                LoopToken::LoopEnd => Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)),
            },
            Token::EOF => Syms::Tokens(Token::EOF),
            Token::Empty => Syms::Tokens(Token::Empty),
        }
    }
}

#[derive(Clone, Eq, Hash, PartialEq, Copy, Debug)]
pub enum Syms {
    InitialSymbol,
    ProgramPrime,
    Program,
    Primitive,
    Loop,
    Tokens(Token),
}

// like having the enum type protection, but I'm to lazy for using the syntax for those enums
// non-terminal
pub const INITIAL_SYMBOL: Syms = Syms::InitialSymbol;
pub const PROGRAM_PRIME: Syms = Syms::ProgramPrime;
pub const PROGRAM: Syms = Syms::Program;
pub const PRIMITIVE: Syms = Syms::Primitive;
pub const LOOP: Syms = Syms::Loop;

// terminals
pub const INCREMENT_POINTER: Syms =
    Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer));
pub const DECREMENT_POINTER: Syms =
    Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer));
pub const INCREMENT_CELL: Syms =
    Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell));
pub const DECREMENT_CELL: Syms =
    Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell));
pub const PRINTVAL: Syms = Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal));
pub const LOOP_INIT: Syms = Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit));
pub const LOOP_END: Syms = Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd));
pub const EOF: Syms = Syms::Tokens(Token::EOF);

pub const EMPTY: Syms = Syms::Tokens(Token::Empty);

// reduction_states, they begin from 15 cause of the size of the lr0
pub const R0: ReductionId = 15;
pub const R1: ReductionId = 16;
pub const R2: ReductionId = 17;
pub const R3: ReductionId = 18;
pub const R4: ReductionId = 19;
pub const R5: ReductionId = 20;
pub const R6: ReductionId = 21;
pub const R7: ReductionId = 22;
pub const R8: ReductionId = 23;
pub const R9: ReductionId = 24;
pub const R10: ReductionId = 25;

pub const LOWER_BOUND_SHIFTS_STATES: ReductionId = R0;

pub const STATES_WITH_REDUCE: [ReductionId; 10] = [3, 4, 5, 7, 8, 9, 10, 11, 12, 14];
pub const STATES_SHIFTS: [ReductionId; 5] = [0, 1, 2, 6, 13];

pub type ReductionId = usize;
pub type StateId = usize;

macro_rules! shift_state {
    ($($x:expr),+ $(,)?) => {
        std::collections::HashMap::from([$($x),+])
    };
}

macro_rules! reduce_state {
    ($reduce_state_num:expr) => {
        std::collections::HashMap::from([
            (INCREMENT_POINTER, $reduce_state_num),
            (DECREMENT_POINTER, $reduce_state_num),
            (INCREMENT_CELL, $reduce_state_num),
            (DECREMENT_CELL, $reduce_state_num),
            (PRINTVAL, $reduce_state_num),
            (LOOP_INIT, $reduce_state_num),
            (LOOP_END, $reduce_state_num),
            (EOF, $reduce_state_num),
            (EMPTY, $reduce_state_num),
            (PROGRAM_PRIME, $reduce_state_num),
            (PROGRAM, $reduce_state_num),
            (LOOP, $reduce_state_num),
            (PRIMITIVE, $reduce_state_num),
        ])
    };
}

// we can combine both in one, even tho they don't do the same between them, we can compose them on
// different decision depending in which of 'state' we are on
pub const ACTION_AND_GOTO_STATES: LazyLock<[HashMap<Syms, StateId>; 15]> = LazyLock::new(|| {
    [
        shift_state!(
            (INCREMENT_POINTER, 7),
            (DECREMENT_POINTER, 8),
            (INCREMENT_CELL, 9),
            (DECREMENT_CELL, 10),
            (PRINTVAL, 11),
            (LOOP_INIT, 6),
            (EMPTY, 3),
            (PROGRAM_PRIME, 1),
            (PROGRAM, 2),
            (LOOP, 5),
            (PRIMITIVE, 4)
        ),
        shift_state!((EOF, ACC)),
        shift_state!(
            (INCREMENT_POINTER, 7),
            (DECREMENT_POINTER, 8),
            (INCREMENT_CELL, 9),
            (DECREMENT_CELL, 10),
            (PRINTVAL, 11),
            (LOOP_INIT, 6),
            (EMPTY, 3),
            (PROGRAM_PRIME, 12),
            (PROGRAM, 2),
            (LOOP, 5),
            (PRIMITIVE, 4)
        ),
        reduce_state!(R2),
        reduce_state!(R3),
        reduce_state!(R4),
        shift_state!(
            (INCREMENT_POINTER, 7),
            (DECREMENT_POINTER, 8),
            (INCREMENT_CELL, 9),
            (DECREMENT_CELL, 10),
            (PRINTVAL, 11),
            (EMPTY, 3),
            (PROGRAM, 2),
            (PROGRAM_PRIME, 13),
            (LOOP, 5),
            (PRIMITIVE, 4)
        ),
        reduce_state!(R6),
        reduce_state!(R7),
        reduce_state!(R8),
        reduce_state!(R9),
        reduce_state!(R10),
        reduce_state!(R1),
        shift_state!((LOOP_END, 14)),
        reduce_state!(R5),
    ]
});

#[derive(Clone, Debug)]
pub struct ReductionState {
    lhs: Syms,
    rhs: Vec<Syms>,
}

macro_rules! reduction_state {
    ($lhs:expr, $rhs_vec:expr) => {
        ReductionState {
            lhs: $lhs,
            rhs: $rhs_vec.into(),
        }
    };
}

pub const REDUCTION_STATES: LazyLock<[ReductionState; 11]> = LazyLock::new(|| {
    [
        reduction_state!(INITIAL_SYMBOL, [PROGRAM_PRIME]),
        reduction_state!(PROGRAM_PRIME, [PROGRAM, PROGRAM_PRIME]),
        reduction_state!(PROGRAM_PRIME, [EMPTY]),
        reduction_state!(PROGRAM, [PRIMITIVE]),
        reduction_state!(PROGRAM, [LOOP]),
        reduction_state!(LOOP, [LOOP_INIT, PROGRAM_PRIME, LOOP_END]),
        reduction_state!(PRIMITIVE, [INCREMENT_POINTER]),
        reduction_state!(PRIMITIVE, [DECREMENT_POINTER]),
        reduction_state!(PRIMITIVE, [INCREMENT_CELL]),
        reduction_state!(PRIMITIVE, [DECREMENT_CELL]),
        reduction_state!(PRIMITIVE, [PRINTVAL]),
    ]
});

// all nodes
pub trait ProgramTrait: Debug {}

#[derive(Debug)]
pub struct InitialSymbol {
    pub left: Box<dyn ProgramTrait>,
}

#[derive(Debug)]
pub struct ProgramPrime {
    pub left: Box<dyn ProgramTrait>,
    pub right: Box<dyn ProgramTrait>,
}

#[derive(Debug)]
pub struct Program {
    pub left: Box<dyn ProgramTrait>,
}

#[derive(Debug)]
pub struct Loop {
    pub left: Box<dyn ProgramTrait>,
}

#[derive(Debug)]
pub struct Primitive {
    pub val: Syms,
}

#[derive(Debug)]
pub struct EmptyProd;

impl ProgramTrait for InitialSymbol {}
impl ProgramTrait for ProgramPrime {}
impl ProgramTrait for Program {}
impl ProgramTrait for Loop {}
impl ProgramTrait for Primitive {}
impl ProgramTrait for EmptyProd {}

#[derive(Debug, PartialEq)]
pub enum FrontendError {
    Parsing(ParsingError),
    Parser(ParserError),
    Lexer(LexerError),
}

#[derive(Debug, PartialEq)]
pub enum ParsingError {
    DaspRsTunningError,
}

#[derive(Debug, PartialEq)]
pub enum ParserError {
    AstFetchError,
    SymStackEmpty,
    NotDetectableNextState,
    NotFoundReduction,
}

#[derive(Debug, PartialEq)]
pub enum LexerError {
    NotRecognizedLexeme(u32),
    SrcCodeIndexOutOfBounds,
}

#[derive(Debug, PartialEq)]
pub enum ParserStatus {
    KeepParsing,
    Acc,
}

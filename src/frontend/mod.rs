pub mod lexer;
pub mod parser;
pub mod parsing;

use std::{cell::LazyCell, collections::HashMap, sync::LazyLock};

pub const LEXEME_SPACE_FZ: u32 = 522;

// just a number that can't be reach through the states
pub const NOT_ACTION: usize = 254;
pub const ACC: usize = 255;

// reduce states
pub const R0: usize = 15;
pub const R1: usize = 16;
pub const R2: usize = 17;
pub const R3: usize = 18;
pub const R4: usize = 19;
pub const R5: usize = 20;
pub const R6: usize = 21;
pub const R7: usize = 22;
pub const R8: usize = 23;

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum Token {
    IncrementPointer,
    DecrementPointer,
    IncrementCell,
    DecrementCell,
    LoopInit,
    LoopEnd,
    PrintVal,
    EOF,
}

#[derive(Clone, Eq, Hash, PartialEq)]
pub enum Syms {
    Program,
    Primitive,
    Loop,
    Tokens(Token),
    Empty,
}

// The actions that will be made in the parser
// Nums between 0-14 will be shifts, 15-253 will be taken for reduces and 254-255 for diff actions
type ActionNumber = usize;

pub const LR_STATE_TABLE: LazyLock<[HashMap<Syms, ActionNumber>; 15]> = LazyLock::new(|| {
    [
        // State 0
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), 11),
            (Syms::Tokens(Token::DecrementCell), 12),
            (Syms::Tokens(Token::DecrementPointer), 10),
            (Syms::Tokens(Token::IncrementPointer), 9),
            (Syms::Tokens(Token::LoopInit), 4),
            (Syms::Tokens(Token::LoopEnd), NOT_ACTION),
            (Syms::Tokens(Token::PrintVal), 12),
            (Syms::Tokens(Token::EOF), NOT_ACTION),
            (Syms::Empty, 14),
            (Syms::Program, 1),
            (Syms::Loop, 3),
            (Syms::Primitive, 2),
        ]),
        //TODO: all the ones from here and beyond aren't complete yet
        // State 1
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), NOT_ACTION),
            (Syms::Tokens(Token::DecrementCell), NOT_ACTION),
            (Syms::Tokens(Token::DecrementPointer), NOT_ACTION),
            (Syms::Tokens(Token::IncrementPointer), NOT_ACTION),
            (Syms::Tokens(Token::LoopInit), NOT_ACTION),
            (Syms::Tokens(Token::LoopEnd), NOT_ACTION),
            (Syms::Tokens(Token::PrintVal), NOT_ACTION),
            (Syms::Tokens(Token::EOF), ACC),
            (Syms::Empty, NOT_ACTION),
            (Syms::Program, NOT_ACTION),
            (Syms::Loop, NOT_ACTION),
            (Syms::Primitive, NOT_ACTION),
        ]),
        // State 2
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), NOT_ACTION),
            (Syms::Tokens(Token::DecrementCell), NOT_ACTION),
            (Syms::Tokens(Token::DecrementPointer), NOT_ACTION),
            (Syms::Tokens(Token::IncrementPointer), NOT_ACTION),
            (Syms::Tokens(Token::LoopInit), 4),
            (Syms::Tokens(Token::LoopEnd), NOT_ACTION),
            (Syms::Tokens(Token::PrintVal), NOT_ACTION),
            (Syms::Tokens(Token::EOF), NOT_ACTION),
            (Syms::Empty, 14),
            (Syms::Program, 5),
            (Syms::Loop, 3),
            (Syms::Primitive, NOT_ACTION),
        ]),
        // State 3
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), 11),
            (Syms::Tokens(Token::DecrementCell), 12),
            (Syms::Tokens(Token::DecrementPointer), 10),
            (Syms::Tokens(Token::IncrementPointer), 9),
            (Syms::Tokens(Token::LoopInit), NOT_ACTION),
            (Syms::Tokens(Token::LoopEnd), NOT_ACTION),
            (Syms::Tokens(Token::PrintVal), 12),
            (Syms::Tokens(Token::EOF), NOT_ACTION),
            (Syms::Empty, 14),
            (Syms::Program, 6),
            (Syms::Loop, NOT_ACTION),
            (Syms::Primitive, 2),
        ]),
        // State 4
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), 11),
            (Syms::Tokens(Token::DecrementCell), 12),
            (Syms::Tokens(Token::DecrementPointer), 10),
            (Syms::Tokens(Token::IncrementPointer), 9),
            (Syms::Tokens(Token::LoopInit), NOT_ACTION),
            (Syms::Tokens(Token::LoopEnd), NOT_ACTION),
            (Syms::Tokens(Token::PrintVal), 12),
            (Syms::Tokens(Token::EOF), NOT_ACTION),
            (Syms::Empty, 14),
            (Syms::Program, 7),
            (Syms::Loop, 3),
            (Syms::Primitive, 2),
        ]),
        // State 5
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), R7),
            (Syms::Tokens(Token::DecrementCell), R7),
            (Syms::Tokens(Token::DecrementPointer), R7),
            (Syms::Tokens(Token::IncrementPointer), R7),
            (Syms::Tokens(Token::LoopInit), R7),
            (Syms::Tokens(Token::LoopEnd), R7),
            (Syms::Tokens(Token::PrintVal), R7),
            (Syms::Tokens(Token::EOF), R7),
            (Syms::Empty, R7),
            (Syms::Program, R7),
            (Syms::Loop, R7),
            (Syms::Primitive, R7),
        ]),
        // State 6
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), R8),
            (Syms::Tokens(Token::DecrementCell), R8),
            (Syms::Tokens(Token::DecrementPointer), R8),
            (Syms::Tokens(Token::IncrementPointer), R8),
            (Syms::Tokens(Token::LoopInit), R8),
            (Syms::Tokens(Token::LoopEnd), R8),
            (Syms::Tokens(Token::PrintVal), R8),
            (Syms::Tokens(Token::EOF), R8),
            (Syms::Empty, R8),
            (Syms::Program, R8),
            (Syms::Loop, R8),
            (Syms::Primitive, R8),
        ]),
        // State 7
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), NOT_ACTION),
            (Syms::Tokens(Token::DecrementCell), NOT_ACTION),
            (Syms::Tokens(Token::DecrementPointer), NOT_ACTION),
            (Syms::Tokens(Token::IncrementPointer), NOT_ACTION),
            (Syms::Tokens(Token::LoopInit), NOT_ACTION),
            (Syms::Tokens(Token::LoopEnd), 8),
            (Syms::Tokens(Token::PrintVal), NOT_ACTION),
            (Syms::Tokens(Token::EOF), NOT_ACTION),
            (Syms::Empty, NOT_ACTION),
            (Syms::Program, NOT_ACTION),
            (Syms::Loop, NOT_ACTION),
            (Syms::Primitive, NOT_ACTION),
        ]),
        // State 8
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), R6),
            (Syms::Tokens(Token::DecrementCell), R6),
            (Syms::Tokens(Token::DecrementPointer), R6),
            (Syms::Tokens(Token::IncrementPointer), R6),
            (Syms::Tokens(Token::LoopInit), R6),
            (Syms::Tokens(Token::LoopEnd), R6),
            (Syms::Tokens(Token::PrintVal), R6),
            (Syms::Tokens(Token::EOF), R6),
            (Syms::Empty, R6),
            (Syms::Program, R6),
            (Syms::Loop, R6),
            (Syms::Primitive, R6),
        ]),
        // State 9
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), R1),
            (Syms::Tokens(Token::DecrementCell), R1),
            (Syms::Tokens(Token::DecrementPointer), R1),
            (Syms::Tokens(Token::IncrementPointer), R1),
            (Syms::Tokens(Token::LoopInit), R1),
            (Syms::Tokens(Token::LoopEnd), R1),
            (Syms::Tokens(Token::PrintVal), R1),
            (Syms::Tokens(Token::EOF), R1),
            (Syms::Empty, R1),
            (Syms::Program, R1),
            (Syms::Loop, R1),
            (Syms::Primitive, R1),
        ]),
        // State 10
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), R2),
            (Syms::Tokens(Token::DecrementCell), R2),
            (Syms::Tokens(Token::DecrementPointer), R2),
            (Syms::Tokens(Token::IncrementPointer), R2),
            (Syms::Tokens(Token::LoopInit), R2),
            (Syms::Tokens(Token::LoopEnd), R2),
            (Syms::Tokens(Token::PrintVal), R2),
            (Syms::Tokens(Token::EOF), R2),
            (Syms::Empty, R2),
            (Syms::Program, R2),
            (Syms::Loop, R2),
            (Syms::Primitive, R2),
        ]),
        // State 11
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), R3),
            (Syms::Tokens(Token::DecrementCell), R3),
            (Syms::Tokens(Token::DecrementPointer), R3),
            (Syms::Tokens(Token::IncrementPointer), R3),
            (Syms::Tokens(Token::LoopInit), R3),
            (Syms::Tokens(Token::LoopEnd), R3),
            (Syms::Tokens(Token::PrintVal), R3),
            (Syms::Tokens(Token::EOF), R3),
            (Syms::Empty, R3),
            (Syms::Program, R3),
            (Syms::Loop, R3),
            (Syms::Primitive, R3),
        ]),
        // State 12
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), R4),
            (Syms::Tokens(Token::DecrementCell), R4),
            (Syms::Tokens(Token::DecrementPointer), R4),
            (Syms::Tokens(Token::IncrementPointer), R4),
            (Syms::Tokens(Token::LoopInit), R4),
            (Syms::Tokens(Token::LoopEnd), R4),
            (Syms::Tokens(Token::PrintVal), R4),
            (Syms::Tokens(Token::EOF), R4),
            (Syms::Empty, R4),
            (Syms::Program, R4),
            (Syms::Loop, R4),
            (Syms::Primitive, R4),
        ]),
        // State 13
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), R5),
            (Syms::Tokens(Token::DecrementCell), R5),
            (Syms::Tokens(Token::DecrementPointer), R5),
            (Syms::Tokens(Token::IncrementPointer), R5),
            (Syms::Tokens(Token::LoopInit), R5),
            (Syms::Tokens(Token::LoopEnd), R5),
            (Syms::Tokens(Token::PrintVal), R5),
            (Syms::Tokens(Token::EOF), R5),
            (Syms::Empty, R5),
            (Syms::Program, R5),
            (Syms::Loop, R5),
            (Syms::Primitive, R5),
        ]),
        // State 14
        HashMap::from([
            (Syms::Tokens(Token::IncrementCell), R0),
            (Syms::Tokens(Token::DecrementCell), R0),
            (Syms::Tokens(Token::DecrementPointer), R0),
            (Syms::Tokens(Token::IncrementPointer), R0),
            (Syms::Tokens(Token::LoopInit), R0),
            (Syms::Tokens(Token::LoopEnd), R0),
            (Syms::Tokens(Token::PrintVal), R0),
            (Syms::Tokens(Token::EOF), R0),
            (Syms::Empty, R0),
            (Syms::Program, R0),
            (Syms::Loop, R0),
            (Syms::Primitive, R0),
        ]),
    ]
});

pub struct Node {
    pub tkn: Token,
    pub children: Box<[Node]>,
}

#[derive(Debug, PartialEq)]
pub enum FrontendError {
    NotRecognizedLexeme(u32),
    SrcCodeIndexOutOfBounds,
}

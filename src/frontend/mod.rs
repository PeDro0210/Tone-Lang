pub mod lexer;
pub mod parser;
pub mod parsing;

use std::{cell::LazyCell, collections::HashMap, error::Error, sync::LazyLock};

pub const LEXEME_SPACE_FZ: u32 = 522;

// just a number that can't be reach through the states
pub const NOT_ACTION: usize = 254;
pub const ACC: usize = 255;
pub const NOT_VALID_STATE: usize = 256;

// shifts
pub const INITIAL_STATE: usize = 0;

pub const SHIFTING_STATES: [usize; 6] = [0, 1, 2, 3, 4, 7];
pub const REDUCE_STATES: [usize; 9] = [5, 6, 8, 9, 10, 11, 12, 13, 14];

pub const UPPER_BOUND_SHIFTS_STATES: usize = 14;

pub const LOWER_BOUND_REDUCE_TERMINAL_STATES: usize = 9;
pub const UPPER_BOUND_REDUCE_TERMINAL_STATES: usize = UPPER_BOUND_SHIFTS_STATES;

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
pub enum PrimitiveToken {
    IncrementPointer,
    DecrementPointer,
    IncrementCell,
    DecrementCell,
    PrintVal,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum LoopToken {
    LoopInit,
    LoopEnd,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum Token {
    PrimitiveTokens(PrimitiveToken),
    LoopTokens(LoopToken),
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
        }
    }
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
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                11,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                12,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                10,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                9,
            ),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)), 4),
            (
                Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                12,
            ),
            (Syms::Tokens(Token::EOF), NOT_ACTION),
            (Syms::Empty, 14),
            (Syms::Program, 1),
            (Syms::Loop, 3),
            (Syms::Primitive, 2),
        ]),
        //TODO: all the ones from here and beyond aren't complete yet
        // State 1
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                NOT_ACTION,
            ),
            (Syms::Tokens(Token::EOF), ACC),
            (Syms::Empty, NOT_ACTION),
            (Syms::Program, NOT_ACTION),
            (Syms::Loop, NOT_ACTION),
            (Syms::Primitive, NOT_ACTION),
        ]),
        // State 2
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                NOT_ACTION,
            ),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)), 4),
            (
                Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                NOT_ACTION,
            ),
            (Syms::Tokens(Token::EOF), NOT_ACTION),
            (Syms::Empty, 14),
            (Syms::Program, 5),
            (Syms::Loop, 3),
            (Syms::Primitive, NOT_ACTION),
        ]),
        // State 3
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                11,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                12,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                10,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                9,
            ),
            (
                Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                12,
            ),
            (Syms::Tokens(Token::EOF), NOT_ACTION),
            (Syms::Empty, 14),
            (Syms::Program, 6),
            (Syms::Loop, NOT_ACTION),
            (Syms::Primitive, 2),
        ]),
        // State 4
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                11,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                12,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                10,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                9,
            ),
            (
                Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                12,
            ),
            (Syms::Tokens(Token::EOF), NOT_ACTION),
            (Syms::Empty, 14),
            (Syms::Program, 7),
            (Syms::Loop, 3),
            (Syms::Primitive, 2),
        ]),
        // State 5
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                R7,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                R7,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                R7,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                R7,
            ),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)), R7),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)), R7),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                R7,
            ),
            (Syms::Tokens(Token::EOF), R7),
            (Syms::Empty, R7),
            (Syms::Program, R7),
            (Syms::Loop, R7),
            (Syms::Primitive, R7),
        ]),
        // State 6
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                R8,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                R8,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                R8,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                R8,
            ),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)), R8),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)), R8),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                R8,
            ),
            (Syms::Tokens(Token::EOF), R8),
            (Syms::Empty, R8),
            (Syms::Program, R8),
            (Syms::Loop, R8),
            (Syms::Primitive, R8),
        ]),
        // State 7
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                NOT_ACTION,
            ),
            (
                Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)),
                NOT_ACTION,
            ),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)), 8),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                NOT_ACTION,
            ),
            (Syms::Tokens(Token::EOF), NOT_ACTION),
            (Syms::Empty, NOT_ACTION),
            (Syms::Program, NOT_ACTION),
            (Syms::Loop, NOT_ACTION),
            (Syms::Primitive, NOT_ACTION),
        ]),
        // State 8
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                R6,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                R6,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                R6,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                R6,
            ),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)), R6),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)), R6),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                R6,
            ),
            (Syms::Tokens(Token::EOF), R6),
            (Syms::Empty, R6),
            (Syms::Program, R6),
            (Syms::Loop, R6),
            (Syms::Primitive, R6),
        ]),
        // State 9
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                R1,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                R1,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                R1,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                R1,
            ),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)), R1),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)), R1),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                R1,
            ),
            (Syms::Tokens(Token::EOF), R1),
            (Syms::Empty, R1),
            (Syms::Program, R1),
            (Syms::Loop, R1),
            (Syms::Primitive, R1),
        ]),
        // State 10
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                R2,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                R2,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                R2,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                R2,
            ),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)), R2),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)), R2),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                R2,
            ),
            (Syms::Tokens(Token::EOF), R2),
            (Syms::Empty, R2),
            (Syms::Program, R2),
            (Syms::Loop, R2),
            (Syms::Primitive, R2),
        ]),
        // State 11
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                R3,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                R3,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                R3,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                R3,
            ),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)), R3),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)), R3),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                R3,
            ),
            (Syms::Tokens(Token::EOF), R3),
            (Syms::Empty, R3),
            (Syms::Program, R3),
            (Syms::Loop, R3),
            (Syms::Primitive, R3),
        ]),
        // State 12
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                R4,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                R4,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                R4,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                R4,
            ),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)), R4),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)), R4),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                R4,
            ),
            (Syms::Tokens(Token::EOF), R4),
            (Syms::Empty, R4),
            (Syms::Program, R4),
            (Syms::Loop, R4),
            (Syms::Primitive, R4),
        ]),
        // State 13
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                R5,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                R5,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                R5,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                R5,
            ),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)), R5),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)), R5),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                R5,
            ),
            (Syms::Tokens(Token::EOF), R5),
            (Syms::Empty, R5),
            (Syms::Program, R5),
            (Syms::Loop, R5),
            (Syms::Primitive, R5),
        ]),
        // State 14
        HashMap::from([
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementCell)),
                R0,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementCell)),
                R0,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::DecrementPointer)),
                R0,
            ),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::IncrementPointer)),
                R0,
            ),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)), R0),
            (Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)), R0),
            (
                Syms::Tokens(Token::PrimitiveTokens(PrimitiveToken::PrintVal)),
                R0,
            ),
            (Syms::Tokens(Token::EOF), R0),
            (Syms::Empty, R0),
            (Syms::Program, R0),
            (Syms::Loop, R0),
            (Syms::Primitive, R0),
        ]),
    ]
});

// all nodes
pub trait Program {}

// for having an starting point
pub struct BaseProgram;

pub struct PrimitiveProgramNode<NodeType: Program + ?Sized> {
    pub left: PrimitiveNode,
    pub root: NodeType,
}

pub struct LoopProgramNode<LoopNodeType: Program + ?Sized, NodeType: Program + ?Sized> {
    pub left: LoopNode<LoopNodeType>,
    pub root: NodeType,
}

pub struct EmptyNode;
/* impl for each Program procuction */

pub struct LoopNode<NodeType: Program + ?Sized> {
    // always will be left Token
    pub root: Box<NodeType>,
    // always will be right side
}
pub struct PrimitiveNode {
    pub val: Token,
}

// boilerplate at this point for using the trait
impl Program for BaseProgram {}
impl Program for PrimitiveProgramNode<dyn Program> {}
impl Program for LoopProgramNode<dyn Program, dyn Program> {}
impl Program for EmptyNode {}

#[derive(Debug, PartialEq)]
pub enum FrontendError {
    NotRecognizedLexeme(u32),
    SrcCodeIndexOutOfBounds,
    ParsingError,
}

#[derive(Debug, PartialEq)]
pub enum ParserStatus {
    KeepParsing,
    Acc,
}

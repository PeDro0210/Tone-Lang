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

#[derive(Clone, Eq, Hash, PartialEq, Copy, Debug)]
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

//TODO: do GOTO table and Shift Table

#[derive(Clone)]
pub struct ReductionState {
    lhs: Syms,
    rhs: Vec<Syms>,
}

pub const REDUCTION_STATES: LazyLock<[ReductionState; 9]> = LazyLock::new(|| {
    [
        // the empty one
        ReductionState {
            lhs: Syms::Program,
            rhs: vec![Syms::Empty],
        },
        // the ones which are only lexemes
        ReductionState {
            lhs: Syms::Program,
            rhs: vec![Syms::Tokens(Token::PrimitiveTokens(
                PrimitiveToken::IncrementPointer,
            ))],
        },
        ReductionState {
            lhs: Syms::Program,
            rhs: vec![Syms::Tokens(Token::PrimitiveTokens(
                PrimitiveToken::DecrementPointer,
            ))],
        },
        ReductionState {
            lhs: Syms::Program,
            rhs: vec![Syms::Tokens(Token::PrimitiveTokens(
                PrimitiveToken::IncrementCell,
            ))],
        },
        ReductionState {
            lhs: Syms::Program,
            rhs: vec![Syms::Tokens(Token::PrimitiveTokens(
                PrimitiveToken::DecrementCell,
            ))],
        },
        ReductionState {
            lhs: Syms::Program,
            rhs: vec![Syms::Tokens(Token::PrimitiveTokens(
                PrimitiveToken::PrintVal,
            ))],
        },
        // loop form
        ReductionState {
            lhs: Syms::Program,
            rhs: vec![
                Syms::Tokens(Token::LoopTokens(LoopToken::LoopInit)),
                Syms::Program,
                Syms::Tokens(Token::LoopTokens(LoopToken::LoopEnd)),
            ],
        },
        // non-terminal compose most
        ReductionState {
            lhs: Syms::Program,
            rhs: vec![Syms::Primitive, Syms::Program],
        },
        ReductionState {
            lhs: Syms::Program,
            rhs: vec![Syms::Loop, Syms::Program],
        },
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
    pub val: Syms,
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

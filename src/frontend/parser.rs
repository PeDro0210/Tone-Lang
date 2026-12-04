use std::{cell::LazyCell, collections::HashMap, error::Error, sync::LazyLock};

use crate::frontend::{
    ACC, ACTION_AND_GOTO_STATES, BaseProgram, EOF, EmptyNode, FrontendError, INITIAL_STATE,
    LOWER_BOUND_SHIFTS_STATES, LoopNode, LoopProgramNode, NOT_VALID_STATE, ParserStatus,
    PrimitiveNode, PrimitiveProgramNode, PrimitiveToken, Program, REDUCTION_STATES, STATES_SHIFTS,
    STATES_WITH_REDUCE, Syms, Token,
};

#[derive(PartialEq)]
pub enum TokenRequest {
    Yes,
    No,
}

pub struct ParserReturn {
    pub parser_status: ParserStatus,
    pub next_symbol: TokenRequest,
}

pub struct Parser<RootNodeType: Program + ?Sized> {
    state_stack: Vec<usize>,
    sym_stack: Vec<Syms>,
    parser_status: ParserStatus,
    ast_root: Option<Box<RootNodeType>>,
}

macro_rules! parser_return {
    ($ret_val:expr, $token:expr) => {
        return Ok(ParserReturn {
            parser_status: $ret_val,
            next_symbol: $token,
        })
    };
}

impl Parser<BaseProgram> {
    pub fn new() -> Self {
        Self {
            state_stack: vec![INITIAL_STATE],
            sym_stack: vec![],
            ast_root: None,
            parser_status: ParserStatus::KeepParsing,
        }
    }

    // gotta do an LR parser

    // not using a complicated parsing method cause of how simple the grammar is
    pub fn parse_tkn(&mut self, tkn: &Token) -> Result<ParserReturn, FrontendError> {
        // if none, we know we haven't start going trough the string

        let mut stack_top = *self.state_stack.last().unwrap_or(&&NOT_VALID_STATE);

        println!(
            "Stack state: {:?}, Sym Stack: {:?}, Actual Sym: {:?} --BEFORE",
            self.state_stack, self.sym_stack, tkn
        );

        if STATES_SHIFTS.contains(&stack_top) {
            println!("shift");
            // is a shifting state
            self.state_stack.push(Parser::shift(stack_top, tkn));
            self.sym_stack.push((*tkn).into());

            println!(
                "Stack state: {:?}, Sym Stack: {:?}, Actual Sym: {:?} --AFTER\n",
                self.state_stack, self.sym_stack, tkn
            );
            parser_return!(ParserStatus::KeepParsing, TokenRequest::Yes);
        } else if STATES_WITH_REDUCE.contains(&stack_top) {
            println!("reduce");
            // a reduce state
            let reduce_state = Parser::shift(stack_top, tkn); // this will jus do
            self.reduce(reduce_state);

            stack_top = *self.state_stack.last().unwrap_or(&&NOT_VALID_STATE);
            println!(
                "Stack state: {:?}, Sym Stack: {:?}, Actual Sym: {:?} --AFTER\n",
                self.state_stack, self.sym_stack, tkn
            );

            self.state_stack
                .push(Parser::goto(stack_top, *self.sym_stack.last().unwrap()));

            parser_return!(ParserStatus::KeepParsing, TokenRequest::No);
        // the jump for the reduce, we don't have to place this one in the state_stack
        } else if stack_top == ACC {
            println!("String Accepted");
            self.parser_status = ParserStatus::Acc;
            parser_return!(ParserStatus::Acc, TokenRequest::No);
        }

        Err(FrontendError::ParsingError)
    }

    pub fn parser_status(self) -> ParserStatus {
        self.parser_status
    }

    // just place the next state
    fn shift(state_num: usize, tkn: &Token) -> usize {
        let tkn: Syms = tkn.clone().into();
        let state = **&ACTION_AND_GOTO_STATES[state_num]
            .get(&tkn)
            .unwrap_or(&NOT_VALID_STATE);

        state
    }

    fn goto(state_num: usize, non_terminal: Syms) -> usize {
        let state = **&ACTION_AND_GOTO_STATES[state_num]
            .get(&non_terminal)
            .unwrap_or(&NOT_VALID_STATE);

        state
    }

    fn reduce(&mut self, state_num: usize) {
        let reduction = match REDUCTION_STATES.get(state_num - LOWER_BOUND_SHIFTS_STATES) {
            Some(red) => red.clone(),
            None => {
                panic!("Parsing Error")
            }
        };

        for _ in &reduction.rhs {
            self.sym_stack.pop();
            self.state_stack.pop();
        }

        self.sym_stack.push(reduction.lhs);
    }

    // all productions functions

    fn prim_node_program<NestedType1: Program>(
        &mut self,
        root: NestedType1,
    ) -> PrimitiveProgramNode<NestedType1> {
        PrimitiveProgramNode {
            left: self.prim_node(),
            root,
        }
    }

    fn loop_program_node<NestedType1: Program, NestedType2: Program>(
        &self,
        left: NestedType1,
        root: NestedType2,
    ) -> LoopProgramNode<NestedType1, NestedType2>
    where
        LoopNode<NestedType1>: Program,
    {
        let left = self.loop_node(left);
        LoopProgramNode { left: left, root }
    }

    fn loop_node<NestedType1: Program>(&self, root: NestedType1) -> LoopNode<NestedType1> {
        LoopNode {
            root: Box::new(root),
        }
    }

    fn empty_node() -> EmptyNode {
        EmptyNode
    }

    fn prim_node(&mut self) -> PrimitiveNode {
        PrimitiveNode {
            val: self.sym_stack.pop().unwrap(),
        }
    }
}

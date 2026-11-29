use std::{cell::LazyCell, collections::HashMap, error::Error, sync::LazyLock};

use crate::frontend::{
    ACC, BaseProgram, EmptyNode, FrontendError, INITIAL_STATE, LOWER_BOUND_REDUCE_TERMINAL_STATES,
    LR_STATE_TABLE, LoopNode, LoopProgramNode, NOT_VALID_STATE, ParserStatus, PrimitiveNode,
    PrimitiveProgramNode, PrimitiveToken, Program, R0, R5, R8, REDUCE_STATES, SHIFTING_STATES,
    Syms, Token, UPPER_BOUND_SHIFTS_STATES,
};

pub struct Parser<RootNodeType: Program + ?Sized> {
    state_stack: Vec<usize>,
    sym_stack: Vec<Token>,
    ast_root: Option<Box<RootNodeType>>,
}

impl Parser<BaseProgram> {
    pub fn new() -> Self {
        Self {
            state_stack: vec![INITIAL_STATE],
            sym_stack: vec![Token::EOF],
            ast_root: None,
        }
    }

    // not using a complicated parsing method cause of how simple the grammar is
    pub fn parse_tkn(&mut self, tkn: &Token) -> Result<ParserStatus, FrontendError> {
        let mut stack_top = *self.state_stack.last().unwrap_or(&NOT_VALID_STATE);
        println!("all state stack: {:?}", self.state_stack);

        println!("stack top: {}", stack_top);

        if SHIFTING_STATES.contains(&stack_top) {
            self.state_stack.push(Parser::shift(stack_top, tkn));
            Ok(ParserStatus::KeepParsing)
        } else if REDUCE_STATES.contains(&stack_top) {
            self.sym_stack.pop(); // we will just pop one, cause we know that the not-terminals only
            self.state_stack.pop();
            stack_top = *self.state_stack.last().unwrap_or(&NOT_VALID_STATE);
            self.state_stack.push(Parser::goto(stack_top));
            // have that size
            println!("all state stack: {:?}", self.state_stack);

            Ok(ParserStatus::KeepParsing)
        } else if stack_top == ACC {
            return Ok(ParserStatus::Acc);
        } else {
            // TODO: do the recovery
            return Err(FrontendError::ParsingError);
        }
    }

    // just place the next state
    fn shift(state_num: usize, tkn: &Token) -> usize {
        let tkn: Syms = tkn.clone().into();
        let state = **&LR_STATE_TABLE[state_num]
            .get(&tkn)
            .unwrap_or(&NOT_VALID_STATE);

        state
    }

    fn goto(state_num: usize) -> usize {
        let state = **&LR_STATE_TABLE[state_num]
            .get(&Syms::Primitive)
            .unwrap_or(&NOT_VALID_STATE);

        state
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

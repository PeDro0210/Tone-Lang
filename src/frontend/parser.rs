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
    stack_top: usize,
}

impl Parser<BaseProgram> {
    pub fn new() -> Self {
        Self {
            state_stack: vec![INITIAL_STATE],
            stack_top: INITIAL_STATE,
            sym_stack: vec![Token::EOF],
            ast_root: None,
        }
    }

    // not using a complicated parsing method cause of how simple the grammar is
    pub fn parse_tkn(&mut self, tkn: &Token) -> Result<ParserStatus, FrontendError> {
        self.stack_top = *self.state_stack.last().unwrap_or(&NOT_VALID_STATE);
        let mut state = self.stack_top;

        println!("stack top: {}", self.stack_top);

        let tkn: Syms = tkn.clone().into();

        if SHIFTING_STATES.contains(&state) {
            state = **&LR_STATE_TABLE[self.stack_top]
                .get(&tkn)
                .unwrap_or(&NOT_VALID_STATE);

            println!("we are in {} and shift to {}", self.stack_top, state);

            self.state_stack.push(state);

            Ok(ParserStatus::KeepParsing)
        } else if REDUCE_STATES.contains(&state) {
            let goto_temp = **&LR_STATE_TABLE[state]
                .get(&Syms::Primitive) // we just refering, cause we know that they
                // the only ones which refer to a non-terminal completly
                .unwrap_or(&NOT_VALID_STATE);

            println!("goto state is: {}", goto_temp);

            // we know that we are in terminal territory
            self.sym_stack.pop(); // need to pop N symbols, but it will always be one
            self.stack_top = state;
            self.state_stack.push(goto_temp);
            // now depending on what kind of terminal production, do the mapping for the ast, but
            // for the moment we will just print the val
            println!("reduction state found is: {}", state);
            Ok(ParserStatus::KeepParsing)
        } else if state == ACC {
            return Ok(ParserStatus::Acc);
        } else {
            // TODO: do the recovery
            return Err(FrontendError::ParsingError);
        }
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

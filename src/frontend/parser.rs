use std::{cell::LazyCell, collections::HashMap, error::Error, sync::LazyLock};

use crate::frontend::{
    ACC, BaseProgram, EmptyNode, FrontendError, INITIAL_STATE, LR_STATE_TABLE, LoopNode,
    LoopProgramNode, NOT_VALID_STATE, ParserStatus, PrimitiveNode, PrimitiveProgramNode,
    PrimitiveToken, Program, R0, R5, R8, Syms, Token, UPPER_BOUND_SHIFTS_STATES,
};

pub struct Parser<RootNodeType: Program + ?Sized> {
    state_stack: Vec<usize>,
    temp_stack_state: usize,
    sym_stack: Vec<Token>,
    ast_root: Option<Box<RootNodeType>>,
    stack_top: usize,
}

impl Parser<BaseProgram> {
    pub fn new() -> Self {
        Self {
            state_stack: vec![INITIAL_STATE],
            stack_top: NOT_VALID_STATE,
            sym_stack: vec![Token::EOF],
            temp_stack_state: NOT_VALID_STATE,
            ast_root: None,
        }
    }

    // not using a complicated parsing method cause of how simple the grammar is
    pub fn parse_tkn(&mut self, tkn: &Token) -> Result<ParserStatus, FrontendError> {
        self.stack_top = *self.state_stack.last().unwrap_or(&NOT_VALID_STATE);

        let tkn: Syms = tkn.clone().into();

        let state = **&LR_STATE_TABLE[self.stack_top]
            .get(&tkn)
            .unwrap_or(&NOT_VALID_STATE);

        if state
            == **&LR_STATE_TABLE[self.temp_stack_state]
                .get(&tkn)
                .unwrap_or(&NOT_VALID_STATE)
        // checks if the actual state is the one we
        // looking in the action
        {
            self.state_stack.push(self.temp_stack_state);
            Ok(ParserStatus::KeepParsing)
        } else if state <= R5 && state >= R0 {
            let goto_temp = **&LR_STATE_TABLE[self.temp_stack_state]
                .get(&Syms::Primitive) // we just refering, cause we know that they
                // the only ones which refer to a non-terminal completly
                .unwrap_or(&NOT_VALID_STATE);

            // we know that we are in terminal territory
            self.sym_stack.pop();
            self.stack_top = self.temp_stack_state;
            self.state_stack.push(goto_temp);
            // now depending on what kind of terminal production, do the mapping for the ast, but
            // for the moment we will just print the val
            dbg!("reduction state found is: ", state);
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

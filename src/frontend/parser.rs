use std::{cell::LazyCell, collections::HashMap, sync::LazyLock};

use crate::frontend::{
    BaseProgram, EmptyNode, LoopNode, LoopProgramNode, PrimitiveNode, PrimitiveProgramNode,
    PrimitiveToken, Program, Token,
};

pub struct Parser<RootNodeType: Program + ?Sized> {
    state_stack: Vec<u32>,
    sym_stack: Vec<Token>,
    ast_root: Option<Box<RootNodeType>>,
}

impl Parser<BaseProgram> {
    pub fn new() -> Self {
        Self {
            state_stack: vec![0],
            sym_stack: vec![Token::EOF],
            ast_root: None,
        }
    }

    // not using a complicated parsing method cause of how simple the grammar is
    pub fn parse_tkn(&self, tkn: Token) {
        let stack_sym = self.state_stack.iter().peekable().peek();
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

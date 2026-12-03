use std::{cell::LazyCell, collections::HashMap, error::Error, sync::LazyLock};

use crate::frontend::{
    ACC, BaseProgram, EmptyNode, FrontendError, INITIAL_STATE, LoopNode, LoopProgramNode,
    NOT_VALID_STATE, ParserStatus, PrimitiveNode, PrimitiveProgramNode, PrimitiveToken, Program,
    Syms, Token,
};

pub struct Parser<RootNodeType: Program + ?Sized> {
    state_stack: Vec<usize>,
    sym_stack: Vec<Syms>,
    ast_root: Option<Box<RootNodeType>>,
}

impl Parser<BaseProgram> {
    pub fn new() -> Self {
        Self {
            state_stack: vec![INITIAL_STATE],
            sym_stack: vec![],
            ast_root: None,
        }
    }

    // gotta do an SLR1 parser

    // not using a complicated parsing method cause of how simple the grammar is
    pub fn parse_tkn(&mut self, tkn: &Token) -> Result<ParserStatus, FrontendError> {
        // FIX: parser is going in a good path, the grammar was the problem

        //let mut stack_top = *self.state_stack.last().unwrap_or(&&NOT_VALID_STATE);

        //if SHIFTING_STATES.contains(&stack_top) {
        //    self.state_stack.push(Parser::shift(stack_top, tkn));
        //    Ok(ParserStatus::KeepParsing)
        //} else if REDUCE_STATES.contains(&stack_top) {
        //    // shift is only for ease of use
        //    let reduce_state = Parser::shift(stack_top, tkn);
        //    let (lhs, rhs_size) = self.reduce(reduce_state);

        //    for _ in 0..rhs_size {
        //        self.sym_stack.pop();
        //        self.state_stack.pop();
        //    }

        //    self.state_stack.push(Parser::goto(stack_top, lhs));

        //    // TODO: gotta do the reduction calls actions in here and managing the sym_stack

        //    Ok(ParserStatus::KeepParsing)
        //} else if stack_top == ACC {
        //    return Ok(ParserStatus::Acc);
        //} else {
        //    // TODO: do the recovery
        //    return Err(FrontendError::ParsingError);
        //}
        todo!()
    }

    // just place the next state
    fn shift(state_num: usize, tkn: &Token) -> usize {
        //let tkn: Syms = tkn.clone().into();
        //let state = **&LR_STATE_TABLE[state_num]
        //    .get(&tkn)
        //    .unwrap_or(&NOT_VALID_STATE);

        // state
        todo!()
    }

    fn goto(state_num: usize, non_terminal: Syms) -> usize {
        println!("state num: {state_num:?}, with tkn: {non_terminal:?}");

        //let state = **&LR_STATE_TABLE[state_num]
        //    .get(&non_terminal)
        //    .unwrap_or(&NOT_VALID_STATE);

        //state
        todo!()
    }

    fn reduce(&mut self, state_num: usize) -> (Syms, usize) {
        //println!("State number for reduce: {state_num}");
        //let reduction = match REDUCTION_STATES.get(state_num - UPPER_BOUND_SHIFTS_STATES) {
        //    Some(red) => red.clone(),
        //    None => {
        //        panic!("Parsing Error")
        //    }
        //};

        //for sym in &reduction.rhs {
        //    self.sym_stack.push(*sym);
        //}

        //(reduction.lhs, reduction.rhs.len())
        todo!()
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

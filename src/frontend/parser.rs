use std::{cell::LazyCell, collections::HashMap, sync::LazyLock};

use crate::frontend::{BaseProgram, Program, Token};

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
    pub fn parse_tkn(tkn: Token) {}
}

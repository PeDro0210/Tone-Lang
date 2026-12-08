use std::{
    cell::LazyCell,
    collections::{HashMap, VecDeque},
    error::Error,
    ops::Deref,
    primitive,
    sync::LazyLock,
};

use crate::frontend::{
    ACC, ACTION_AND_GOTO_STATES, DECREMENT_CELL, DECREMENT_POINTER, EMPTY, EOF, EmptyProd,
    FrontendError, INCREMENT_CELL, INCREMENT_POINTER, INITIAL_STATE, INITIAL_SYMBOL, InitialSymbol,
    LOOP, LOOP_END, LOOP_INIT, LOWER_BOUND_SHIFTS_STATES, Loop, LoopToken, NOT_VALID_STATE,
    PRIMITIVE, PRINTVAL, PROGRAM, PROGRAM_PRIME, ParserStatus, Primitive, PrimitiveToken, Program,
    ProgramPrime, ProgramTrait, REDUCTION_STATES, STATES_SHIFTS, STATES_WITH_REDUCE, Syms, Token,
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

pub struct Parser {
    state_stack: Vec<usize>,
    sym_stack: Vec<Syms>,
    node_stack: VecDeque<Box<dyn ProgramTrait>>,
    parser_status: ParserStatus,
    ast_root: Option<Box<dyn ProgramTrait>>,
}

macro_rules! parser_return {
    ($ret_val:expr, $token:expr) => {
        return Ok(ParserReturn {
            parser_status: $ret_val,
            next_symbol: $token,
        })
    };
}

impl Parser {
    pub fn new() -> Self {
        Self {
            state_stack: vec![INITIAL_STATE],
            sym_stack: Vec::new(),
            node_stack: VecDeque::new(),
            ast_root: None,
            parser_status: ParserStatus::KeepParsing,
        }
    }

    // gotta do an LR parser

    // not using a complicated parsing method cause of how simple the grammar is
    pub fn parse_tkn(&mut self, tkn: &Token) -> Result<ParserReturn, FrontendError> {
        // if none, we know we haven't start going trough the string

        let mut stack_top = *self.state_stack.last().unwrap_or(&&NOT_VALID_STATE);

        println!("state_stack: {:?}, tkn:{tkn:?}", self.state_stack);

        if STATES_SHIFTS.contains(&stack_top) {
            // is a shifting state
            self.state_stack.push(Parser::shift(stack_top, tkn));
            self.sym_stack.push((*tkn).into());
            println!(
                "after pops in shift: sym_stack: {:?},state_stack: {:?}",
                self.sym_stack, self.state_stack
            );

            parser_return!(ParserStatus::KeepParsing, TokenRequest::Yes);
        } else if STATES_WITH_REDUCE.contains(&stack_top) {
            // a reduce state
            let reduce_state = Parser::shift(stack_top, tkn); // this will jus do
            self.reduce(reduce_state)?;

            stack_top = *self.state_stack.last().unwrap_or(&&NOT_VALID_STATE);
            self.state_stack
                .push(Parser::goto(stack_top, *self.sym_stack.last().unwrap()));

            parser_return!(ParserStatus::KeepParsing, TokenRequest::No);
        // the jump for the reduce, we don't have to place this one in the state_stack
        } else if stack_top == ACC {
            self.ast_root = Some(self.node_stack.pop_back().expect("Parsing Error"));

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

        println!("state_num:{state_num:?}, state:{state:?}, sym:{non_terminal:?}");
        state
    }

    fn reduce(&mut self, state_num: usize) -> Result<(), FrontendError> {
        let reduction = match REDUCTION_STATES.get(state_num - LOWER_BOUND_SHIFTS_STATES) {
            Some(red) => red.clone(),
            None => {
                panic!("Parsing Error")
            }
        };

        // dunno if it will work in the first place, I invetented all of this out of the bloom

        //TODO: need to refactor stuff about the error managament

        // now we do creation in the nodes to the node_stack
        for sym in reduction.rhs.clone() {
            match sym {
                INITIAL_SYMBOL => {}
                PROGRAM_PRIME => {
                    // program prime can come from, PROGRAM_PRIME or LOOP

                    match reduction.lhs.clone() {
                        PROGRAM_PRIME => {
                            let left = match self.node_stack.pop_back() {
                                Some(right) => right,
                                None => Box::new(EmptyProd),
                            };

                            let right = match self.node_stack.pop_back() {
                                Some(left) => left,
                                None => Box::new(EmptyProd),
                            };

                            let program_prime = ProgramPrime { left, right };

                            self.node_stack.push_back(Box::new(program_prime));
                        }
                        LOOP => {
                            let left = match self.node_stack.pop_back() {
                                Some(left) => left,
                                None => Box::new(EmptyProd),
                            };

                            let program_prime = Loop { left };

                            self.node_stack.push_back(Box::new(program_prime));
                        }
                        INITIAL_SYMBOL => {
                            // this one goes to the accept state directly
                        }
                        _ => {}
                    }

                    continue;
                }
                // fuck dry
                PROGRAM => {
                    let left = match self.node_stack.pop_back() {
                        Some(left) => left,
                        None => Box::new(EmptyProd),
                    };

                    let right = match self.node_stack.pop_back() {
                        Some(left) => left,
                        None => Box::new(EmptyProd),
                    };

                    let program_prime = ProgramPrime { left, right };

                    self.node_stack.push_back(Box::new(program_prime));

                    continue;
                }
                PRIMITIVE => {
                    let left = self.node_stack.pop_back().expect("Parsing error");
                    let program = Program { left };

                    self.node_stack.push_front(Box::new(program));

                    continue;
                }
                LOOP => {
                    let left = self.node_stack.pop_back().expect("Parsing error");
                    let program = Loop { left };

                    self.node_stack.push_back(Box::new(program));

                    continue;
                }
                EMPTY => {
                    let left = match self.node_stack.pop_back() {
                        Some(right) => right,
                        None => Box::new(EmptyProd),
                    };

                    let right = match self.node_stack.pop_back() {
                        Some(left) => left,
                        None => Box::new(EmptyProd),
                    };

                    let program_prime = ProgramPrime { left, right };

                    self.node_stack.push_back(Box::new(program_prime));

                    continue;
                }
                // fuck dry
                INCREMENT_POINTER | DECREMENT_POINTER | INCREMENT_CELL | DECREMENT_CELL
                | PRINTVAL | EOF => {
                    let val = *self.sym_stack.last().expect("Parsing Error");
                    let primitive = Primitive { val };

                    self.node_stack.push_back(Box::new(primitive));

                    continue;
                }
                _ => {}
            }

            continue;
        }

        for _ in reduction.rhs.clone() {
            self.sym_stack.pop();
            self.state_stack.pop();
        }

        self.sym_stack.push(reduction.lhs);

        println!(
            "after pops in reduction: sym_stack: {:?},state_stack: {:?}, reduction: {:?}",
            self.sym_stack, self.state_stack, reduction
        );
        Ok(())
    }

    pub fn get_ast_root(self) -> Result<Box<dyn ProgramTrait>, FrontendError> {
        match self.ast_root {
            Some(ast) => Ok(ast),
            None => Err(FrontendError::AstFetchError),
        }
    }
}

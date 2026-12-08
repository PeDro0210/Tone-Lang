use tone_lang::frontend::parser::TokenRequest;
use tone_lang::frontend::{
    DECREMENT_CELL, DECREMENT_POINTER, EmptyProd, FrontendError, INCREMENT_CELL, INCREMENT_POINTER,
    InitialSymbol, Loop, PRINTVAL, Primitive, Program, ProgramPrime, Syms,
};
use tone_lang::frontend::{LoopToken, PrimitiveToken, Token, parser::Parser};

fn parse_call(tkns: Vec<Token>) -> Result<Parser, FrontendError> {
    use tone_lang::frontend::ParserStatus;
    let mut tkns = tkns.into_iter().peekable();
    let mut tkn = tkns.next().unwrap();
    let mut parser = Parser::new();

    loop {
        match parser.parse_tkn(&tkn) {
            Ok(ret) => {
                if ret.next_symbol == TokenRequest::Yes {
                    tkn = match tkns.next() {
                        Some(tkn) => tkn,
                        None => Token::EOF,
                    };
                }

                if ret.parser_status == ParserStatus::Acc {
                    break;
                }
            }
            Err(err) => {
                println!("{tkn:?}");
                return Err(err);
            }
        }
    }
    Ok(parser)
}

#[test]
fn parsing_one_symbol() {
    let tkns = vec![
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::Empty, // use as a joker
    ];

    let parser = match parse_call(tkns) {
        Ok(par) => par,
        Err(err) => {
            panic!("{err:?}")
        }
    };

    let expected_ast = Box::new(ProgramPrime {
        right: Box::new(EmptyProd),
        left: Box::new(ProgramPrime {
            right: Box::new(EmptyProd),
            left: Box::new(ProgramPrime {
                left: Box::new(Program {
                    left: Box::new(Primitive {
                        val: INCREMENT_CELL,
                    }),
                }),
                right: Box::new(EmptyProd),
            }),
        }),
    });

    let parser_ast = &parser.get_ast_root().unwrap();

    println!("\nPARSER_AST: {:#?}\n", parser_ast);
    println!("EXPECT_AST: {:#?}\n", expected_ast);

    assert_eq!(format!("{:?}", parser_ast), format!("{expected_ast:?}"));
}

#[test]
fn parsing_two_symbol() {
    let tkns = vec![
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::PrimitiveTokens(PrimitiveToken::DecrementCell),
        Token::Empty, // use as a joker
    ];

    let parser = match parse_call(tkns) {
        Ok(par) => par,
        Err(err) => {
            panic!("{err:?}")
        }
    };

    let expected_ast = Box::new(ProgramPrime {
        left: Box::new(ProgramPrime {
            left: Box::new(ProgramPrime {
                left: Box::new(ProgramPrime {
                    left: Box::new(ProgramPrime {
                        left: Box::new(Program {
                            left: Box::new(Primitive {
                                val: INCREMENT_CELL,
                            }),
                        }),
                        right: Box::new(Program {
                            left: Box::new(Primitive {
                                val: DECREMENT_CELL,
                            }),
                        }),
                    }),
                    right: Box::new(EmptyProd),
                }),
                right: Box::new(EmptyProd),
            }),
            right: Box::new(EmptyProd),
        }),
        right: Box::new(EmptyProd),
    });

    let parser_ast = &parser.get_ast_root().unwrap();

    println!("\nPARSER_AST: {:#?}\n", parser_ast);
    println!("EXPECT_AST: {:#?}\n", expected_ast);

    assert_eq!(format!("{:?}", parser_ast), format!("{expected_ast:?}"));
}

#[test]
fn parsing_multiple() {
    let tkns = vec![
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::PrimitiveTokens(PrimitiveToken::DecrementCell),
        Token::PrimitiveTokens(PrimitiveToken::DecrementPointer),
        Token::PrimitiveTokens(PrimitiveToken::IncrementPointer),
        Token::PrimitiveTokens(PrimitiveToken::PrintVal),
        Token::Empty, // use as a joker
    ];

    let parser = parse_call(tkns).unwrap();

    let expected_ast = Box::new(ProgramPrime {
        left: Box::new(ProgramPrime {
            left: Box::new(ProgramPrime {
                left: Box::new(ProgramPrime {
                    left: Box::new(ProgramPrime {
                        left: Box::new(ProgramPrime {
                            left: Box::new(ProgramPrime {
                                left: Box::new(ProgramPrime {
                                    left: Box::new(ProgramPrime {
                                        left: Box::new(ProgramPrime {
                                            left: Box::new(ProgramPrime {
                                                left: Box::new(Program {
                                                    left: Box::new(Primitive {
                                                        val: INCREMENT_CELL,
                                                    }),
                                                }),
                                                right: Box::new(Program {
                                                    left: Box::new(Primitive {
                                                        val: DECREMENT_CELL,
                                                    }),
                                                }),
                                            }),
                                            right: Box::new(Program {
                                                left: Box::new(Primitive {
                                                    val: DECREMENT_POINTER,
                                                }),
                                            }),
                                        }),
                                        right: Box::new(Program {
                                            left: Box::new(Primitive {
                                                val: INCREMENT_POINTER,
                                            }),
                                        }),
                                    }),
                                    right: Box::new(Program {
                                        left: Box::new(Primitive { val: PRINTVAL }),
                                    }),
                                }),
                                right: Box::new(EmptyProd),
                            }),
                            right: Box::new(EmptyProd),
                        }),
                        right: Box::new(EmptyProd),
                    }),
                    right: Box::new(EmptyProd),
                }),
                right: Box::new(EmptyProd),
            }),
            right: Box::new(EmptyProd),
        }),
        right: Box::new(EmptyProd),
    });

    let parser_ast = &parser.get_ast_root().unwrap();

    println!("\nPARSER_AST: {:#?}\n", parser_ast);
    println!("EXPECT_AST: {:#?}\n", expected_ast);

    assert_eq!(format!("{:?}", parser_ast), format!("{expected_ast:?}"));
}


#[test]
fn parsing_loop() {
    let tkns = vec![
        Token::LoopTokens(LoopToken::LoopInit),
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::Empty, // use as a joker
        Token::LoopTokens(LoopToken::LoopEnd),
        Token::Empty, // use as a joker
    ];

    let parser = parse_call(tkns).unwrap();

    let expected_ast = Box::new(ProgramPrime {
        left: Box::new(ProgramPrime {
            left: Box::new(ProgramPrime {
                left: Box::new(Program {
                    left: Box::new(Loop {
                        left: Box::new(ProgramPrime {
                            left: Box::new(ProgramPrime {
                                left: Box::new(ProgramPrime {
                                    left: Box::new(Program {
                                        left: Box::new(Primitive {
                                            val: INCREMENT_CELL,
                                        }),
                                    }),
                                    right: Box::new(EmptyProd),
                                }),
                                right: Box::new(EmptyProd),
                            }),
                            right: Box::new(EmptyProd),
                        }),
                    }),
                }),
                right: Box::new(EmptyProd),
            }),
            right: Box::new(EmptyProd),
        }),
        right: Box::new(EmptyProd),
    });

    let parser_ast = &parser.get_ast_root().unwrap();
    println!("\nPARSER_AST: {:#?}\n", parser_ast);
    println!("EXPECT_AST: {:#?}\n", expected_ast);

    assert_eq!(format!("{:?}", parser_ast), format!("{expected_ast:?}"));
}

#[test]
fn parsing_nested() {
    let tkns = vec![
        Token::LoopTokens(LoopToken::LoopInit),
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::PrimitiveTokens(PrimitiveToken::DecrementPointer),
        Token::LoopTokens(LoopToken::LoopInit),
        Token::PrimitiveTokens(PrimitiveToken::PrintVal),
        Token::Empty, // use as a joker
        Token::LoopTokens(LoopToken::LoopEnd),
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::Empty, // use as a joker
        Token::LoopTokens(LoopToken::LoopEnd),
        Token::Empty, // use as a joker
    ];

    let parser = parse_call(tkns).unwrap();

   let expected_ast = 
    Box::new(ProgramPrime {
    left: Box::new(ProgramPrime {
        left: Box::new(ProgramPrime {
            left: Box::new(Program {
                left: Box::new(Loop {
                    left: Box::new(ProgramPrime {
                        left: Box::new(ProgramPrime {
                            left: Box::new(ProgramPrime {
                                left: Box::new(ProgramPrime {
                                    left: Box::new(ProgramPrime {
                                        left: Box::new(ProgramPrime {
                                            left: Box::new(ProgramPrime {
                                                left: Box::new(ProgramPrime {
                                                    left: Box::new(ProgramPrime {
                                                        left: Box::new(Program {
                                                            left: Box::new(Loop {
                                                                left: Box::new(ProgramPrime {
                                                                    left: Box::new(ProgramPrime {
                                                                        left: Box::new(ProgramPrime {
                                                                            left: Box::new(Program {
                                                                                left: Box::new(Primitive {
                                                                                    val: INCREMENT_CELL,
                                                                                }),
                                                                            }),
                                                                            right: Box::new(Program {
                                                                                left: Box::new(Primitive {
                                                                                    val: DECREMENT_POINTER,
                                                                                }),
                                                                            }),
                                                                        }),
                                                                        right: Box::new(Program {
                                                                            left: Box::new(Primitive {
                                                                                val: PRINTVAL,
                                                                            }),
                                                                        }),
                                                                    }),
                                                                    right: Box::new(EmptyProd),
                                                                }),
                                                            }),
                                                        }),
                                                        right: Box::new(Program {
                                                            left: Box::new(Primitive {
                                                                    val: INCREMENT_CELL,
                                                                }),
                                                            }),
                                                        }),
                                                        right: Box::new(EmptyProd),
                                                    }),
                                                    right: Box::new(EmptyProd),
                                                }),
                                                right: Box::new(EmptyProd),
                                            }),
                                            right: Box::new(EmptyProd),
                                        }),
                                        right: Box::new(EmptyProd),
                                    }),
                                    right: Box::new(EmptyProd),
                                }),
                                right: Box::new(EmptyProd),
                            }),
                            right: Box::new(EmptyProd),
                        }),
                    }),
                }),
                right: Box::new(EmptyProd),
            }),
            right: Box::new(EmptyProd),
        }),
        right: Box::new(EmptyProd),
    });

    let parser_ast = &parser.get_ast_root().unwrap();                     
    println!("\nPARSER_AST: {:#?}\n", parser_ast);                        
    println!("EXPECT_AST: {:#?}\n", expected_ast);                        
                                                                      
    assert_eq!(format!("{:?}", parser_ast), format!("{expected_ast:?}"));
}
#[test]
fn one_with_mistake() -> Result<(), ()> {
    let tkns = vec![
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::LoopTokens(LoopToken::LoopInit),
        Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
        Token::LoopTokens(LoopToken::LoopEnd),
        Token::Empty, // use as a joker
        Token::LoopTokens(LoopToken::LoopEnd),
        Token::Empty, // use as a joker
    ];

    match parse_call(tkns) {
        Err(_) => {
            return Ok(());
        }
        Ok(_) => {
            return Err(());
        }
    }
}

use tone_lang::frontend::{
    INCREMENT_CELL_FZ, LEXEME_SPACE_FZ, LOOP_END_FZ, LOOP_INIT_FZ, LoopToken, PrimitiveToken,
    Token,
    lexer::Lexer,
    parsing::{EOF_VAL, new_src_code_iter},
};

#[test]
fn matching_one_token() {
    let src_code = new_src_code_iter(vec![INCREMENT_CELL_FZ, EOF_VAL]);

    let mut lexer = Lexer::new(src_code);

    let mut tkns: Vec<Token> = vec![];

    loop {
        if let Ok(tkn) = lexer.get_next_tkn() {
            println!("tkn: {tkn:?}");
            tkns.push(tkn);
            continue;
        }
        break;
    }

    assert_eq!(
        vec![
            Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
            Token::Empty,
            Token::EOF
        ],
        tkns
    )
}

#[test]
fn multiple_tkn() {
    let src_code = new_src_code_iter(vec![
        INCREMENT_CELL_FZ,
        LEXEME_SPACE_FZ,
        INCREMENT_CELL_FZ,
        LEXEME_SPACE_FZ,
        LOOP_INIT_FZ,
        LEXEME_SPACE_FZ,
        INCREMENT_CELL_FZ,
        LEXEME_SPACE_FZ,
        LOOP_END_FZ,
        EOF_VAL,
    ]);

    let mut lexer = Lexer::new(src_code);

    let mut tkns: Vec<Token> = vec![];

    loop {
        if let Ok(tkn) = lexer.get_next_tkn() {
            println!("tkn: {tkn:?}");
            tkns.push(tkn);
            continue;
        }
        break;
    }

    assert_eq!(
        vec![
            Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
            Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
            Token::LoopTokens(LoopToken::LoopInit),
            Token::PrimitiveTokens(PrimitiveToken::IncrementCell),
            Token::Empty,
            Token::LoopTokens(LoopToken::LoopEnd),
            Token::Empty,
            Token::EOF
        ],
        tkns
    )
}

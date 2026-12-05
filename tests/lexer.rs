use tone_lang::frontend::{
    EMPTY_INITIAL_VAL, FrontendError, INCREMENT_CELL_FZ, PrimitiveToken, Token,
    lexer::Lexer,
    parsing::{EOF_VAL, SrcCodeIter, new_src_code_iter},
};

#[test]
fn matching_one_token() {
    let src_code = new_src_code_iter(vec![EMPTY_INITIAL_VAL, INCREMENT_CELL_FZ, EOF_VAL]);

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

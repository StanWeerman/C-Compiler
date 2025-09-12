use std::collections::VecDeque;

use crate::compiler::{lexer::token::Token, parser::ast::AST};

pub mod ast;

pub struct Parser {}

impl Parser {
    pub fn new() -> Parser {
        Parser {}
    }
    pub fn parse(&mut self, tokens: &mut VecDeque<Token>) -> AST {
        let ast = AST::parse(tokens);
        println!("{:#?}", ast);
        return ast;
    }
}

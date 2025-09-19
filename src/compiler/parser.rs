use std::collections::VecDeque;

use crate::compiler::{Options, lexer::token::Token, parser::ast::AST};

pub mod ast;

pub struct Parser {}

impl Parser {
    pub fn new() -> Parser {
        Parser {}
    }
    pub fn parse(&mut self, tokens: &mut VecDeque<Token>, options: &Options) -> AST {
        let ast = AST::parse(tokens);
        if options.option.d {
            println!("{:#?}", ast);
        }
        return ast;
    }
}

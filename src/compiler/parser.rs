use std::collections::VecDeque;

use crate::compiler::{Options, lexer::token::Token, parser::ast::AST};

pub mod ast;

pub struct Parser {}

impl Parser {
    pub fn new() -> Parser {
        Parser {}
    }

    // Initial Parse
    pub fn parse(&mut self, tokens: &mut VecDeque<Token>, options: &Options) -> AST {
        let ast = AST::parse(tokens);
        if options.option.d {
            println!("{:#?}", ast);
        }
        return ast;
    }

    // Semantic analysis
    pub fn analyze(&mut self, ast: &mut AST, options: &Options) -> usize {
        // Variable Resolution
        let var_count = ast.resolve();
        if options.option.d {
            println!("{:#?}", ast);
        }
        var_count
    }
}

pub mod tac;

use crate::compiler::{Options, parser::ast::AST, tacker::tac::TAC};

// TACKY (Three-Address-Code) Generator
pub struct Tacker {}

impl Tacker {
    pub fn new() -> Tacker {
        Tacker {}
    }
    pub fn tack(&mut self, ast: &AST, var_count: usize, options: &Options) -> TAC {
        let tac = TAC::tack(ast, var_count);
        if options.option.d {
            println!("{:#?}", tac);
        }
        return tac;
    }
}

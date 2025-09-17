pub mod tac;

use crate::compiler::{parser::ast::AST, tacker::tac::TAC};

// TACKY (Three-Address-Code) Generator
pub struct Tacker {}

impl Tacker {
    pub fn new() -> Tacker {
        Tacker {}
    }
    pub fn tack(&mut self, ast: &AST) -> TAC {
        let tac = TAC::tack(ast);
        println!("{:#?}", tac);
        return tac;
    }
}

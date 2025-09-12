pub mod aast;

use crate::compiler::{generator::aast::AAST, parser::ast::AST};

// Assembly Generator
pub struct Generator {}

impl Generator {
    pub fn new() -> Generator {
        Generator {}
    }
    pub fn generate(&mut self, ast: &AST) -> AAST {
        let aast = AAST::generate(ast);
        println!("{:?}", aast);
        return aast;
    }
}

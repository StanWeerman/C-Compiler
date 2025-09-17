pub mod aast;

use crate::compiler::{generator::aast::AAST, tacker::tac::TAC};

// Assembly Generator
pub struct Generator {}

impl Generator {
    pub fn new() -> Generator {
        Generator {}
    }
    pub fn generate(&mut self, tac: &TAC) -> AAST {
        // Initial Pass
        let mut aast = AAST::generate(tac);
        println!("Initial: {:?}", aast);

        // Pass to Replace Pseudo Registers
        let stack_offset = aast.pseudo_pass();
        println!("Pseudo: {:?}", aast);

        // Pass to do Small Fixes:
        // 1. Insert AllocateStack
        // 2. Fix invalid Mov instructions
        aast.fix_pass(stack_offset);
        println!("Fix: {:?}", aast);

        return aast;
    }
}

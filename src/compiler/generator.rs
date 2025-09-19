pub mod aast;

use crate::compiler::{Options, generator::aast::AAST, tacker::tac::TAC};

// Assembly Generator
pub struct Generator {}

impl Generator {
    pub fn new() -> Generator {
        Generator {}
    }
    pub fn generate(&mut self, tac: &TAC, options: &Options) -> AAST {
        // Initial Pass
        let mut aast = AAST::generate(tac);
        if options.option.d {
            println!("Initial: {:?}", aast);
        }

        // Pass to Replace Pseudo Registers
        let stack_offset = aast.pseudo_pass();
        if options.option.d {
            println!("Pseudo: {:?}", aast);
        }

        // Pass to do Small Fixes:
        // 1. Insert AllocateStack
        // 2. Fix invalid Mov instructions
        aast.fix_pass(stack_offset);
        if options.option.d {
            println!("Fix: {:?}", aast);
        }

        return aast;
    }
}

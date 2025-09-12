use std::env;

use crate::compiler::Driver;

pub mod compiler;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut compiler = Driver::new(args);
    compiler.run()
}

use std::{fs::File, io::BufWriter};

use crate::compiler::{Options, generator::aast::AAST};

pub struct Emitter {}

impl Emitter {
    pub fn new() -> Emitter {
        Emitter {}
    }
    pub fn emit(&mut self, options: &Options, aast: &mut AAST) {
        let file =
            File::create(options.path.with_extension("s")).expect("Should be able to make file");
        let mut writer = BufWriter::new(file);
        aast.emit(&mut writer);
    }
}

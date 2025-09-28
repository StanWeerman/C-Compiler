pub mod emitter;
pub mod generator;
pub mod lexer;
pub mod parser;
pub mod tacker;

use std::{ffi::OsStr, path::PathBuf, process::Command};

use crate::compiler::{
    emitter::Emitter, generator::Generator, lexer::Lexer, parser::Parser, tacker::Tacker,
};

pub struct Driver {
    options: Options,
}

pub struct Options {
    pub option: DriverOption,
    pub path: PathBuf,
}

impl Driver {
    pub fn new(args: Vec<String>) -> Driver {
        let mut option = DriverOption::new();
        let path = if let Some(path) = args.iter().find(|s| s.ends_with(".c")) {
            path
        } else {
            panic!("No File Found")
        };
        if args.len() == 1 {
            panic!("No File Given");
        }
        if args.len() > 2 {
            for arg in &args[1..] {
                option.check(&arg.as_str());
            }
        }
        Driver {
            options: Options {
                option,
                path: PathBuf::from(&path.clone()),
            },
        }
    }
    pub fn run(&mut self) {
        // Preprocessing
        self.preprocess();

        // Lexer
        let mut lexer = Lexer::new();
        let mut tokens = lexer.lex(&self.options);
        if self.options.option.lex {
            return;
        }

        // Parser
        let mut parser = Parser::new();
        let mut ast = parser.parse(&mut tokens, &self.options);
        if self.options.option.parse {
            return;
        }

        // Validate
        let var_count = parser.analyze(&mut ast, &self.options);
        if self.options.option.validate {
            return;
        }

        // TACKY (Three-Address_Code) TACKING (Generation)
        let mut tacker = Tacker::new();
        let mut tac = tacker.tack(&ast, var_count, &self.options);
        if self.options.option.tacky {
            return;
        }

        // Assembly Generation
        let mut generator = Generator::new();
        let mut aast = generator.generate(&tac, &self.options);
        if self.options.option.codegen {
            return;
        }

        // Code Emission
        let mut emitter = Emitter::new();
        emitter.emit(&self.options, &mut aast);
        if self.options.option.s {
            return;
        }

        // Assemble and Link
        self.assemble()
    }
    pub fn preprocess(&mut self) {
        Command::new("gcc")
            .args([
                OsStr::new("-E"),
                OsStr::new("-P"),
                self.options.path.as_os_str(),
                OsStr::new("-o"),
                self.options.path.with_extension("i").as_os_str(),
            ])
            .output()
            .expect("failed to execute preprocess");
    }
    pub fn assemble(&mut self) {
        Command::new("gcc")
            .args([
                self.options.path.with_extension("s").as_os_str(),
                OsStr::new("-o"),
                self.options.path.with_extension("").as_os_str(),
            ])
            .output()
            .expect("failed to execute assemble");
    }
}

pub struct DriverOption {
    pub lex: bool,
    pub parse: bool,
    pub tacky: bool,
    pub codegen: bool,
    pub validate: bool,
    pub s: bool,
    pub d: bool,
}

impl DriverOption {
    pub fn new() -> DriverOption {
        DriverOption {
            lex: false,
            parse: false,
            tacky: false,
            codegen: false,
            validate: false,
            s: false,
            d: false,
        }
    }
    pub fn check(&mut self, arg: &str) {
        match arg {
            "--lex" => self.lex = true,
            "--parse" => self.parse = true,
            "--tacky" => self.tacky = true,
            "--codegen" => self.codegen = true,
            "--validate" => self.validate = true,
            "-S" => self.s = true,
            "-D" => self.d = true,
            _ => {}
        };
    }
}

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
        let mut option = DriverOption::Full;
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
                option = match arg.as_str() {
                    "--lex" => DriverOption::Lex,
                    "--parse" => DriverOption::Parse,
                    "--tacky" => DriverOption::Tacky,
                    "--codegen" => DriverOption::Codegen,
                    "-S" => DriverOption::Lex,
                    _ => DriverOption::Full,
                };
                if option != DriverOption::Full {
                    break;
                }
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
        if self.options.option == DriverOption::Lex {
            return;
        }

        // Parser
        let mut parser = Parser::new();
        let ast = parser.parse(&mut tokens);
        if self.options.option == DriverOption::Parse {
            return;
        }

        // TACKY (Three-Address_Code) TACKING (Generation)
        let mut tacker = Tacker::new();
        let mut tac = tacker.tack(&ast);
        if self.options.option == DriverOption::Tacky {
            return;
        }

        // Assembly Generation
        let mut generator = Generator::new();
        let mut aast = generator.generate(&tac);
        if self.options.option == DriverOption::Codegen {
            return;
        }

        // Code Emission
        let mut emitter = Emitter::new();
        emitter.emit(&self.options, &mut aast);
        if self.options.option == DriverOption::S {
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

#[derive(PartialEq, PartialOrd)]
pub enum DriverOption {
    Full,
    Lex,
    Parse,
    Tacky,
    Codegen,
    S,
}

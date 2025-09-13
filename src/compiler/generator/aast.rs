use std::{
    fs::File,
    io::{BufWriter, Write},
};

use crate::compiler::parser::ast::{
    AST, ExpressionAST, FunctionAST, IdentifierAST, StatementAST, Type,
};

#[derive(Debug)]
pub enum AAST {
    Program(FunctionAAST),
}

impl AAST {
    pub fn generate(ast: &AST) -> AAST {
        match ast {
            AST::Program(function) => AAST::Program(FunctionAAST::generate(function)),
        }
    }
    pub fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            AAST::Program(function) => {
                function.emit(writer);
            }
        }
    }
}

#[derive(Debug)]
pub enum FunctionAAST {
    Function {
        name: IdentifierAAST,
        instructions: Vec<InstructionAAST>,
    },
}

impl FunctionAAST {
    pub fn generate(function: &FunctionAST) -> FunctionAAST {
        match function {
            FunctionAST::Function {
                name,
                body,
                ret_type,
            } => FunctionAAST::Function {
                name: IdentifierAAST::generate(name),
                instructions: InstructionAAST::generate(body),
            },
        }
    }

    fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            FunctionAAST::Function { name, instructions } => {
                name.emit(writer);
                for instruction in instructions {
                    instruction.emit(writer);
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum IdentifierAAST {
    Identifier(String),
}

impl IdentifierAAST {
    fn generate(identifier: &IdentifierAST) -> IdentifierAAST {
        match identifier {
            IdentifierAST::Identifier(name) => IdentifierAAST::Identifier(name.clone()),
        }
    }

    fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            IdentifierAAST::Identifier(name) => {
                writer
                    .write(format!("\t.global _{}\n", name).as_bytes())
                    .expect("Couldn't write to file");
                writer
                    .write(format!("_{}:\n", name).as_bytes())
                    .expect("Couldn't write to file");
            }
        };
    }
}

#[derive(Debug)]
pub enum InstructionAAST {
    Mov { src: OperandAAST, dst: OperandAAST },
    Ret,
}

impl InstructionAAST {
    fn generate(statement: &StatementAST) -> Vec<InstructionAAST> {
        let mut instructions = Vec::new();
        match statement {
            StatementAST::Return(expression) => {
                instructions.push(InstructionAAST::Mov {
                    src: OperandAAST::generate(expression),
                    dst: OperandAAST::Register,
                });
                instructions.push(InstructionAAST::Ret);
            }
        }
        return instructions;
    }

    fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            InstructionAAST::Mov { src, dst } => {
                writer
                    .write("\tmovl ".as_bytes())
                    .expect("Couldn't write to file");
                src.emit(writer);
                writer
                    .write(", ".as_bytes())
                    .expect("Couldn't write to file");
                dst.emit(writer);
                writer
                    .write("\n".as_bytes())
                    .expect("Couldn't write to file");
            }
            InstructionAAST::Ret => {
                writer
                    .write(format!("\tret\n").as_bytes())
                    .expect("Couldn't write to file");
            }
        };
    }
}

#[derive(Debug)]
pub enum OperandAAST {
    Imm(i32),
    Register,
}
impl OperandAAST {
    fn generate(expression: &ExpressionAST) -> OperandAAST {
        match expression {
            ExpressionAST::Constant(val) => match val {
                Type::Int(val) => OperandAAST::Imm(*val),
            },
            ExpressionAST::UnaryOperator(op, exp) => todo!(),
        }
    }

    fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            OperandAAST::Imm(val) => writer
                .write(&format!("${}", val).as_bytes())
                .expect("Couldn't write to file"),
            OperandAAST::Register => writer
                .write("%eax".as_bytes())
                .expect("Couldn't write to file"),
        };
    }
}

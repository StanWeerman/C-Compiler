use std::{
    collections::HashMap,
    fs::File,
    io::{BufWriter, Write},
};

use crate::compiler::tacker::tac::{
    FunctionTAC, IdentifierTAC, InstructionTAC, OperatorTAC, TAC, ValueTAC,
};

#[derive(Debug)]
pub enum AAST {
    Program(FunctionAAST),
}

impl AAST {
    pub fn generate(tac: &TAC) -> AAST {
        match tac {
            TAC::Program(function) => AAST::Program(FunctionAAST::generate(function)),
        }
    }
    // Replace pseudo registers with registers
    // Return the stack offset for given function
    pub fn pseudo_pass(&mut self) -> i32 {
        match self {
            AAST::Program(function) => match function {
                FunctionAAST::Function {
                    name: _,
                    instructions,
                } => {
                    let mut reg_map = (HashMap::new(), &mut -4);
                    for instruction in instructions {
                        match instruction {
                            InstructionAAST::Mov { src, dst } => {
                                src.set_stack(&mut reg_map);
                                dst.set_stack(&mut reg_map);
                            }
                            InstructionAAST::Unary(operator, operand) => {
                                operand.set_stack(&mut reg_map);
                            }
                            _ => {}
                        }
                    }
                    return *reg_map.1 + 4;
                }
            },
        }
    }
    // Replace pseudo registers with registers
    pub fn fix_pass(&mut self, stack_offset: i32) {
        match self {
            AAST::Program(function) => match function {
                FunctionAAST::Function {
                    name: _,
                    instructions,
                } => {
                    // 1. Insert AllocateStack
                    instructions.insert(0, InstructionAAST::AllocateStack(stack_offset));
                    let mut new_instructions = Vec::new();
                    // 2. Fix invalid Mov instructions
                    for (i, instruction) in instructions.iter_mut().enumerate() {
                        match instruction {
                            InstructionAAST::Mov { src, dst } => {
                                match (&src, &dst) {
                                    (
                                        &&mut OperandAAST::Stack(src_offset),
                                        &&mut OperandAAST::Stack(dst_offset),
                                    ) => {
                                        new_instructions.push((
                                            i,
                                            InstructionAAST::Mov {
                                                src: OperandAAST::Register(RegisterAAST::R10),
                                                dst: dst.clone(),
                                            },
                                        ));

                                        *instruction = InstructionAAST::Mov {
                                            src: src.clone(),
                                            dst: OperandAAST::Register(RegisterAAST::R10),
                                        };
                                    }
                                    _ => {}
                                };
                            }
                            _ => {}
                        }
                    }
                    for (i, instruction_tuple) in new_instructions.iter().enumerate() {
                        instructions
                            .insert(instruction_tuple.0 + i + 1, instruction_tuple.1.clone());
                    }
                }
            },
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
    pub fn generate(function: &FunctionTAC) -> FunctionAAST {
        match function {
            FunctionTAC::Function { name, instructions } => FunctionAAST::Function {
                name: IdentifierAAST::generate(name),
                instructions: InstructionAAST::generate_all(instructions),
            },
        }
    }

    fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            FunctionAAST::Function { name, instructions } => {
                name.emit(writer);
                writer
                    .write(format!("\n\tpushq\t%rbp").as_bytes())
                    .expect("Couldn't write to file");
                writer
                    .write(format!("\n\tmovq\t%rsp, %rbp").as_bytes())
                    .expect("Couldn't write to file");
                for instruction in instructions {
                    instruction.emit(writer);
                }
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum IdentifierAAST {
    Identifier(String),
}

impl IdentifierAAST {
    fn generate(identifier: &IdentifierTAC) -> IdentifierAAST {
        match identifier {
            IdentifierTAC::Identifier(name) => IdentifierAAST::Identifier(name.clone()),
        }
    }

    fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            IdentifierAAST::Identifier(name) => {
                writer
                    .write(format!("\t.global _{}", name).as_bytes())
                    .expect("Couldn't write to file");
                writer
                    .write(format!("\n_{}:", name).as_bytes())
                    .expect("Couldn't write to file");
            }
        };
    }
}

#[derive(Debug, Clone)]
pub enum InstructionAAST {
    Mov { src: OperandAAST, dst: OperandAAST },
    Unary(UnaryOperatorAAST, OperandAAST),
    AllocateStack(i32),
    Ret,
}

impl InstructionAAST {
    fn generate_all(instructions: &Vec<InstructionTAC>) -> Vec<InstructionAAST> {
        let mut asm_instructions = Vec::new();
        for instruction in instructions {
            InstructionAAST::generate(instruction, &mut asm_instructions);
        }
        return asm_instructions;
    }
    fn generate(instruction: &InstructionTAC, asm_instructions: &mut Vec<InstructionAAST>) {
        match instruction {
            InstructionTAC::Return(value) => {
                asm_instructions.push(InstructionAAST::Mov {
                    src: OperandAAST::generate(value),
                    dst: OperandAAST::Register(RegisterAAST::AX),
                });
                asm_instructions.push(InstructionAAST::Ret);
            }
            InstructionTAC::Unary(op, src, dst) => {
                asm_instructions.push(InstructionAAST::Mov {
                    src: OperandAAST::generate(src),
                    dst: OperandAAST::generate(dst),
                });
                asm_instructions.push(InstructionAAST::Unary(
                    UnaryOperatorAAST::generate(op),
                    OperandAAST::generate(dst),
                ));
            }
        }
    }

    fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            InstructionAAST::Mov { src, dst } => {
                writer
                    .write("\n\tmovl\t".as_bytes())
                    .expect("Couldn't write to file");
                src.emit(writer);
                writer
                    .write(", ".as_bytes())
                    .expect("Couldn't write to file");
                dst.emit(writer);
            }
            InstructionAAST::Ret => {
                writer
                    .write(format!("\n\tmovq\t%rbp, %rsp").as_bytes())
                    .expect("Couldn't write to file");
                writer
                    .write(format!("\n\tpopq\t%rbp").as_bytes())
                    .expect("Couldn't write to file");
                writer
                    .write(format!("\n\tret\n").as_bytes())
                    .expect("Couldn't write to file");
            }
            InstructionAAST::Unary(operator, operand) => {
                operator.emit(writer);
                operand.emit(writer);
            }
            InstructionAAST::AllocateStack(stack_offset) => {
                writer
                    .write(format!("\n\tsubq\t${}, %rsp", stack_offset.abs()).as_bytes())
                    .expect("Couldn't write to file");
            }
        };
    }
}

#[derive(Debug, Clone)]
pub enum UnaryOperatorAAST {
    Neg,
    Not,
}
impl UnaryOperatorAAST {
    fn generate(op: &OperatorTAC) -> UnaryOperatorAAST {
        match op {
            OperatorTAC::Complement => UnaryOperatorAAST::Not,
            OperatorTAC::Negate => UnaryOperatorAAST::Neg,
        }
    }

    fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            UnaryOperatorAAST::Not => writer
                .write("\n\tnotl\t".as_bytes())
                .expect("Couldn't write to file"),
            UnaryOperatorAAST::Neg => writer
                .write("\n\tnegl\t".as_bytes())
                .expect("Couldn't write to file"),
        };
    }
}

#[derive(Debug, Clone)]
pub enum OperandAAST {
    Imm(i32),
    Register(RegisterAAST),
    Pseudo(IdentifierAAST),
    Stack(i32),
}
impl OperandAAST {
    fn generate(value: &ValueTAC) -> OperandAAST {
        match value {
            ValueTAC::Constant(val) => OperandAAST::Imm(*val),

            ValueTAC::Var(name) => OperandAAST::Pseudo(IdentifierAAST::Identifier(name.clone())),
        }
    }

    fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            OperandAAST::Imm(val) => {
                writer
                    .write(&format!("${}", val).as_bytes())
                    .expect("Couldn't write to file");
            }
            OperandAAST::Register(reg) => reg.emit(writer),
            OperandAAST::Stack(stack_offset) => {
                writer
                    .write(&format!("{}(%rbp)", stack_offset).as_bytes())
                    .expect("Couldn't write to file");
            }
            OperandAAST::Pseudo(name) => {
                panic!("Pseudo register '{:?}' not removed", &name);
            }
        };
    }

    fn set_stack(&mut self, reg_map: &mut (HashMap<IdentifierAAST, i32>, &mut i32)) {
        match self {
            OperandAAST::Pseudo(identifier) => {
                if let Some(stack_offset) = reg_map.0.get(identifier) {
                    *self = OperandAAST::Stack(*stack_offset);
                } else {
                    reg_map.0.insert(identifier.clone(), *reg_map.1);
                    *self = OperandAAST::Stack(*reg_map.1);
                    *reg_map.1 -= 4;
                }
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone)]
pub enum RegisterAAST {
    AX,
    R10,
}
impl RegisterAAST {
    fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            RegisterAAST::AX => writer
                .write("%eax".as_bytes())
                .expect("Couldn't write to file"),
            RegisterAAST::R10 => writer
                .write("%r10d".as_bytes())
                .expect("Couldn't write to file"),
        };
    }
}

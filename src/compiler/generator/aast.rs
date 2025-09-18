use std::{
    collections::HashMap,
    fs::File,
    io::{BufWriter, Write},
};

use crate::compiler::tacker::tac::{
    BinOperatorTAC, FunctionTAC, IdentifierTAC, InstructionTAC, TAC, UnOperatorTAC, ValueTAC,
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
                            InstructionAAST::Unary(_, operand) => {
                                operand.set_stack(&mut reg_map);
                            }
                            InstructionAAST::Binary(_, operand_1, operand_2) => {
                                operand_1.set_stack(&mut reg_map);
                                operand_2.set_stack(&mut reg_map);
                            }
                            InstructionAAST::Idiv(operand) => {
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
                            InstructionAAST::Binary(op, src, dst) => match op {
                                BinOperatorAAST::Add
                                | BinOperatorAAST::Sub
                                | BinOperatorAAST::And
                                | BinOperatorAAST::Or
                                | BinOperatorAAST::Xor => {
                                    match (&src, &dst) {
                                        (
                                            &&mut OperandAAST::Stack(src_offset),
                                            &&mut OperandAAST::Stack(dst_offset),
                                        ) => {
                                            new_instructions.push((
                                                i - 1,
                                                InstructionAAST::Mov {
                                                    dst: OperandAAST::Register(RegisterAAST::R10),
                                                    src: src.clone(),
                                                },
                                            ));

                                            *instruction = InstructionAAST::Binary(
                                                op.clone(),
                                                OperandAAST::Register(RegisterAAST::R10),
                                                dst.clone(),
                                            );
                                        }
                                        _ => {}
                                    };
                                }
                                BinOperatorAAST::Left | BinOperatorAAST::Right => match src {
                                    OperandAAST::Imm(_) => {}
                                    _ => {
                                        new_instructions.push((
                                            i - 1,
                                            InstructionAAST::Mov {
                                                src: src.clone(),
                                                dst: OperandAAST::Register(RegisterAAST::ECX),
                                            },
                                        ));

                                        *instruction = InstructionAAST::Binary(
                                            op.clone(),
                                            OperandAAST::Register(RegisterAAST::CL),
                                            dst.clone(),
                                        );
                                    }
                                },
                                BinOperatorAAST::Mult => {
                                    new_instructions.push((
                                        i - 1,
                                        InstructionAAST::Mov {
                                            src: dst.clone(),
                                            dst: OperandAAST::Register(RegisterAAST::R11),
                                        },
                                    ));
                                    new_instructions.push((
                                        i,
                                        InstructionAAST::Mov {
                                            src: OperandAAST::Register(RegisterAAST::R11),
                                            dst: dst.clone(),
                                        },
                                    ));
                                    *instruction = InstructionAAST::Binary(
                                        BinOperatorAAST::Mult,
                                        src.clone(),
                                        OperandAAST::Register(RegisterAAST::R11),
                                    );
                                }
                            },
                            InstructionAAST::Idiv(operand) => match operand {
                                OperandAAST::Imm(val) => {
                                    new_instructions.push((
                                        i - 1,
                                        InstructionAAST::Mov {
                                            src: operand.clone(),
                                            dst: OperandAAST::Register(RegisterAAST::R10),
                                        },
                                    ));
                                    *instruction = InstructionAAST::Idiv(OperandAAST::Register(
                                        RegisterAAST::R10,
                                    ));
                                }
                                _ => {}
                            },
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
    Unary(UnOperatorAAST, OperandAAST),
    Binary(BinOperatorAAST, OperandAAST, OperandAAST),
    Idiv(OperandAAST),
    Cdq,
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
                    UnOperatorAAST::generate(op),
                    OperandAAST::generate(dst),
                ));
            }
            InstructionTAC::Binary(op, src1, src2, dst) => match op {
                BinOperatorTAC::Add
                | BinOperatorTAC::Sub
                | BinOperatorTAC::Mult
                | BinOperatorTAC::And
                | BinOperatorTAC::Or
                | BinOperatorTAC::Xor
                | BinOperatorTAC::Left
                | BinOperatorTAC::Right => {
                    asm_instructions.push(InstructionAAST::Mov {
                        src: OperandAAST::generate(src1),
                        dst: OperandAAST::generate(dst),
                    });
                    asm_instructions.push(InstructionAAST::Binary(
                        BinOperatorAAST::generate(op),
                        OperandAAST::generate(src2),
                        OperandAAST::generate(dst),
                    ));
                }
                BinOperatorTAC::Div => {
                    asm_instructions.push(InstructionAAST::Mov {
                        src: OperandAAST::generate(src1),
                        dst: OperandAAST::Register(RegisterAAST::AX),
                    });
                    asm_instructions.push(InstructionAAST::Cdq);
                    asm_instructions.push(InstructionAAST::Idiv(OperandAAST::generate(src2)));
                    asm_instructions.push(InstructionAAST::Mov {
                        src: OperandAAST::Register(RegisterAAST::AX),
                        dst: OperandAAST::generate(dst),
                    });
                }
                BinOperatorTAC::Rem => {
                    asm_instructions.push(InstructionAAST::Mov {
                        src: OperandAAST::generate(src1),
                        dst: OperandAAST::Register(RegisterAAST::AX),
                    });
                    asm_instructions.push(InstructionAAST::Cdq);
                    asm_instructions.push(InstructionAAST::Idiv(OperandAAST::generate(src2)));
                    asm_instructions.push(InstructionAAST::Mov {
                        src: OperandAAST::Register(RegisterAAST::DX),
                        dst: OperandAAST::generate(dst),
                    });
                }
                _ => todo!(),
            },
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
            InstructionAAST::Binary(operator, src_operand, dst_operand) => {
                operator.emit(writer);
                src_operand.emit(writer);
                writer
                    .write(format!(", ").as_bytes())
                    .expect("Couldn't write to file");
                dst_operand.emit(writer);
            }
            InstructionAAST::Idiv(operand) => {
                writer
                    .write("\n\tidivl\t".as_bytes())
                    .expect("Couldn't write to file");
                operand.emit(writer);
            }
            InstructionAAST::Cdq => {
                writer
                    .write("\n\tcdq\t".as_bytes())
                    .expect("Couldn't write to file");
            }
        };
    }
}

#[derive(Debug, Clone)]
pub enum UnOperatorAAST {
    Neg,
    Not,
}
impl UnOperatorAAST {
    fn generate(op: &UnOperatorTAC) -> UnOperatorAAST {
        match op {
            UnOperatorTAC::Complement => UnOperatorAAST::Not,
            UnOperatorTAC::Negate => UnOperatorAAST::Neg,
            UnOperatorTAC::Not => todo!(),
        }
    }

    fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            UnOperatorAAST::Not => writer
                .write("\n\tnotl\t".as_bytes())
                .expect("Couldn't write to file"),
            UnOperatorAAST::Neg => writer
                .write("\n\tnegl\t".as_bytes())
                .expect("Couldn't write to file"),
        };
    }
}

#[derive(Debug, Clone)]
pub enum BinOperatorAAST {
    Add,
    Sub,
    Mult,
    And,
    Or,
    Xor,
    Left,
    Right,
}
impl BinOperatorAAST {
    fn generate(op: &BinOperatorTAC) -> BinOperatorAAST {
        match op {
            BinOperatorTAC::Add => BinOperatorAAST::Add,
            BinOperatorTAC::Sub => BinOperatorAAST::Sub,
            BinOperatorTAC::Mult => BinOperatorAAST::Mult,
            BinOperatorTAC::And => BinOperatorAAST::And,
            BinOperatorTAC::Or => BinOperatorAAST::Or,
            BinOperatorTAC::Xor => BinOperatorAAST::Xor,
            BinOperatorTAC::Left => BinOperatorAAST::Left,
            BinOperatorTAC::Right => BinOperatorAAST::Right,
            _ => panic!("Not a binary operator: {:?}", op),
        }
    }

    fn emit(&self, writer: &mut BufWriter<File>) {
        match self {
            BinOperatorAAST::Add => writer
                .write("\n\taddl\t".as_bytes())
                .expect("Couldn't write to file"),
            BinOperatorAAST::Sub => writer
                .write("\n\tsubl\t".as_bytes())
                .expect("Couldn't write to file"),
            BinOperatorAAST::Mult => writer
                .write("\n\timull\t".as_bytes())
                .expect("Couldn't write to file"),
            BinOperatorAAST::And => writer
                .write("\n\tandl\t".as_bytes())
                .expect("Couldn't write to file"),
            BinOperatorAAST::Or => writer
                .write("\n\torl\t".as_bytes())
                .expect("Couldn't write to file"),
            BinOperatorAAST::Xor => writer
                .write("\n\txorl\t".as_bytes())
                .expect("Couldn't write to file"),
            BinOperatorAAST::Left => writer
                .write("\n\tshll\t".as_bytes())
                .expect("Couldn't write to file"),
            BinOperatorAAST::Right => writer
                .write("\n\tsarl\t".as_bytes())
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
    DX,
    R11,
    ECX,
    CL,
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
            RegisterAAST::DX => writer
                .write("%edx".as_bytes())
                .expect("Couldn't write to file"),
            RegisterAAST::R11 => writer
                .write("%r11d".as_bytes())
                .expect("Couldn't write to file"),
            RegisterAAST::ECX => writer
                .write("%ecx".as_bytes())
                .expect("Couldn't write to file"),
            RegisterAAST::CL => writer
                .write("%cl".as_bytes())
                .expect("Couldn't write to file"),
        };
    }
}

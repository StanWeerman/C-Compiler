use core::fmt;

use crate::compiler::parser::ast::{
    AST, BinOperatorAST, BlockItemAST, DeclarationAST, ExpressionAST, FunctionAST, IdentifierAST,
    StatementAST, Type, UnOperatorAST,
};

#[derive(Debug)]
pub enum TAC {
    Program(FunctionTAC),
}

impl TAC {
    pub fn tack(ast: &AST, label_count: usize) -> TAC {
        let mut label_count = label_count;
        match ast {
            AST::Program(function) => TAC::Program(FunctionTAC::tack(function, &mut label_count)),
        }
    }
}

#[derive(Debug)]
pub enum FunctionTAC {
    Function {
        name: IdentifierTAC,
        instructions: Vec<InstructionTAC>,
    },
}

impl FunctionTAC {
    pub fn tack(function: &FunctionAST, label_count: &mut usize) -> FunctionTAC {
        match function {
            FunctionAST::Function {
                name,
                body,
                ret_type,
            } => FunctionTAC::Function {
                name: IdentifierTAC::tack(name, label_count),
                instructions: InstructionTAC::tack_all(body, label_count),
            },
        }
    }
}

#[derive(Debug, Clone)]
pub enum IdentifierTAC {
    Identifier(String),
}

impl IdentifierTAC {
    fn tack(identifier: &IdentifierAST, label_count: &mut usize) -> IdentifierTAC {
        match identifier {
            IdentifierAST::Identifier(name) => IdentifierTAC::Identifier(name.clone()),
        }
    }
}

#[derive()]
pub enum InstructionTAC {
    Return(ValueTAC),
    // Op, src, dst
    Unary(UnOperatorTAC, ValueTAC, ValueTAC),
    // Op, src1, src2, dst
    Binary(BinOperatorTAC, ValueTAC, ValueTAC, ValueTAC),
    // src, dst
    Copy(ValueTAC, ValueTAC),
    // target
    Jump(IdentifierTAC),
    // condition, target
    JumpIfZero(ValueTAC, IdentifierTAC),
    // condition, target
    JumpIfNotZero(ValueTAC, IdentifierTAC),
    Label(IdentifierTAC),
}

impl InstructionTAC {
    fn tack_all(blocks: &Vec<BlockItemAST>, label_count: &mut usize) -> Vec<InstructionTAC> {
        let mut reg_count = 0;
        let mut instructions = Vec::new();
        for block in blocks {
            match block {
                BlockItemAST::S(statement) => InstructionTAC::tack_statement(
                    statement,
                    &mut instructions,
                    &mut reg_count,
                    label_count,
                ),
                BlockItemAST::D(declaration) => match declaration {
                    DeclarationAST::Declaration { name, init } => {
                        if let Some(init) = init {
                            InstructionTAC::tack_expression(
                                init,
                                &mut instructions,
                                &mut reg_count,
                                label_count,
                            );
                        }
                    }
                },
            }
        }
        instructions.push(InstructionTAC::Return(ValueTAC::Constant(0)));
        return instructions;
    }
    fn tack_statement(
        statement: &StatementAST,
        instructions: &mut Vec<InstructionTAC>,
        reg_count: &mut usize,
        label_count: &mut usize,
    ) {
        match statement {
            StatementAST::Return(expression) => {
                let ret = InstructionTAC::tack_expression(
                    expression,
                    instructions,
                    reg_count,
                    label_count,
                );
                instructions.push(InstructionTAC::Return((ret)));
            }
            StatementAST::Expression(expression) => {
                InstructionTAC::tack_expression(expression, instructions, reg_count, label_count);
            }
            StatementAST::If {
                condition,
                then,
                els,
            } => {
                let else_label = IdentifierTAC::Identifier(format!("if_else{}", label_count));
                let end_label = IdentifierTAC::Identifier(format!("if_end{}", label_count));
                *label_count += 1;

                let condition = InstructionTAC::tack_expression(
                    condition,
                    instructions,
                    reg_count,
                    label_count,
                );
                instructions.push(InstructionTAC::JumpIfZero(condition, else_label.clone()));

                InstructionTAC::tack_statement(
                    &then.borrow(),
                    instructions,
                    reg_count,
                    label_count,
                );
                if let Some(els) = els {
                    instructions.push(InstructionTAC::Jump(end_label.clone()));
                    instructions.push(InstructionTAC::Label(else_label));

                    InstructionTAC::tack_statement(
                        &els.borrow(),
                        instructions,
                        reg_count,
                        label_count,
                    );
                    instructions.push(InstructionTAC::Label(end_label));
                } else {
                    instructions.push(InstructionTAC::Label(else_label));
                }
            }
            StatementAST::Null => {}
        };
    }
    fn tack_expression(
        expression: &ExpressionAST,
        instructions: &mut Vec<InstructionTAC>,
        reg_count: &mut usize,
        label_count: &mut usize,
    ) -> ValueTAC {
        match expression {
            ExpressionAST::Conditional(condition, first, second) => {
                let second_label =
                    IdentifierTAC::Identifier(format!("conditional_second{}", label_count));
                let end_label =
                    IdentifierTAC::Identifier(format!("conditional_end{}", label_count));
                *label_count += 1;

                let dst_name = make_temporary(reg_count);
                let result = ValueTAC::Var(dst_name);

                let condition = InstructionTAC::tack_expression(
                    &condition.borrow(),
                    instructions,
                    reg_count,
                    label_count,
                );
                instructions.push(InstructionTAC::JumpIfZero(condition, second_label.clone()));

                let value_1 = InstructionTAC::tack_expression(
                    &first.borrow(),
                    instructions,
                    reg_count,
                    label_count,
                );
                instructions.push(InstructionTAC::Copy(value_1, result.clone()));
                instructions.push(InstructionTAC::Jump(end_label.clone()));

                instructions.push(InstructionTAC::Label(second_label));

                let value_2 = InstructionTAC::tack_expression(
                    &second.borrow(),
                    instructions,
                    reg_count,
                    label_count,
                );
                instructions.push(InstructionTAC::Copy(value_2, result.clone()));

                instructions.push(InstructionTAC::Label(end_label));
                result
            }
            ExpressionAST::Constant(val_type) => ValueTAC::Constant(get_value(val_type)),
            ExpressionAST::UnaryOperator(op, exp) => match op {
                UnOperatorAST::PostDecrement | UnOperatorAST::PostIncrement => {
                    let src = InstructionTAC::tack_expression(
                        &exp.borrow(),
                        instructions,
                        reg_count,
                        label_count,
                    );
                    let src_dst_name = make_temporary(reg_count);
                    let src_dst = ValueTAC::Var(src_dst_name);

                    instructions.push(InstructionTAC::Copy(src.clone(), src_dst.clone()));

                    let dst_name = make_temporary(reg_count);
                    let dst = ValueTAC::Var(dst_name);
                    let tacky_op = UnOperatorTAC::tack(op);
                    instructions.push(InstructionTAC::Unary(tacky_op, src.clone(), dst.clone()));

                    instructions.push(InstructionTAC::Copy(dst, src.clone()));

                    return src_dst;
                }
                UnOperatorAST::PreDecrement | UnOperatorAST::PreIncrement => {
                    let src = InstructionTAC::tack_expression(
                        &exp.borrow(),
                        instructions,
                        reg_count,
                        label_count,
                    );

                    let dst_name = make_temporary(reg_count);
                    let dst = ValueTAC::Var(dst_name);
                    let tacky_op = UnOperatorTAC::tack(op);
                    instructions.push(InstructionTAC::Unary(tacky_op, src.clone(), dst.clone()));

                    instructions.push(InstructionTAC::Copy(dst.clone(), src.clone()));

                    return dst;
                }
                _ => {
                    let src = InstructionTAC::tack_expression(
                        &exp.borrow(),
                        instructions,
                        reg_count,
                        label_count,
                    );

                    let dst_name = make_temporary(reg_count);
                    let dst = ValueTAC::Var(dst_name);
                    let tacky_op = UnOperatorTAC::tack(op);
                    instructions.push(InstructionTAC::Unary(tacky_op, src, dst.clone()));
                    return dst;
                }
            },
            ExpressionAST::BinaryOperator(op, exp_1, exp_2) => match op {
                BinOperatorAST::LogicAnd => {
                    let false_label =
                        IdentifierTAC::Identifier(format!("and_false{}", label_count));
                    let end_label = IdentifierTAC::Identifier(format!("and_end{}", label_count));
                    *label_count += 1;

                    let dst_name = make_temporary(reg_count);
                    let result = ValueTAC::Var(dst_name);

                    let value_1 = InstructionTAC::tack_expression(
                        &exp_1.borrow(),
                        instructions,
                        reg_count,
                        label_count,
                    );
                    instructions.push(InstructionTAC::JumpIfZero(value_1, false_label.clone()));

                    let value_2 = InstructionTAC::tack_expression(
                        &exp_2.borrow(),
                        instructions,
                        reg_count,
                        label_count,
                    );
                    instructions.push(InstructionTAC::JumpIfZero(value_2, false_label.clone()));

                    instructions.push(InstructionTAC::Copy(ValueTAC::Constant(1), result.clone()));
                    instructions.push(InstructionTAC::Jump(end_label.clone()));
                    instructions.push(InstructionTAC::Label(false_label));
                    instructions.push(InstructionTAC::Copy(ValueTAC::Constant(0), result.clone()));
                    instructions.push(InstructionTAC::Label(end_label));
                    result
                }
                BinOperatorAST::LogicOr => {
                    let true_label = IdentifierTAC::Identifier(format!("or_true{}", label_count));
                    let end_label = IdentifierTAC::Identifier(format!("or_end{}", label_count));
                    *label_count += 1;

                    let dst_name = make_temporary(reg_count);
                    let result = ValueTAC::Var(dst_name);

                    let value_1 = InstructionTAC::tack_expression(
                        &exp_1.borrow(),
                        instructions,
                        reg_count,
                        label_count,
                    );
                    instructions.push(InstructionTAC::JumpIfNotZero(value_1, true_label.clone()));

                    let value_2 = InstructionTAC::tack_expression(
                        &exp_2.borrow(),
                        instructions,
                        reg_count,
                        label_count,
                    );
                    instructions.push(InstructionTAC::JumpIfNotZero(value_2, true_label.clone()));

                    instructions.push(InstructionTAC::Copy(ValueTAC::Constant(0), result.clone()));
                    instructions.push(InstructionTAC::Jump(end_label.clone()));
                    instructions.push(InstructionTAC::Label(true_label));
                    instructions.push(InstructionTAC::Copy(ValueTAC::Constant(1), result.clone()));
                    instructions.push(InstructionTAC::Label(end_label));
                    result
                }
                _ => {
                    let value_1 = InstructionTAC::tack_expression(
                        &exp_1.borrow(),
                        instructions,
                        reg_count,
                        label_count,
                    );
                    let value_2 = InstructionTAC::tack_expression(
                        &exp_2.borrow(),
                        instructions,
                        reg_count,
                        label_count,
                    );

                    let dst_name = make_temporary(reg_count);
                    let dst = ValueTAC::Var(dst_name);

                    let tacky_op = BinOperatorTAC::tack(op);
                    instructions.push(InstructionTAC::Binary(
                        tacky_op,
                        value_1,
                        value_2,
                        dst.clone(),
                    ));

                    return dst;
                }
            },
            ExpressionAST::Var(val) => ValueTAC::Var(match val {
                IdentifierAST::Identifier(val) => val.clone(),
            }),
            ExpressionAST::Assignment(op, var, rhs) => {
                let result = InstructionTAC::tack_expression(
                    &rhs.borrow(),
                    instructions,
                    reg_count,
                    label_count,
                );
                match *var.borrow() {
                    ExpressionAST::Var(ref val) => {
                        let var = ValueTAC::Var(match val {
                            IdentifierAST::Identifier(val) => val.clone(),
                        });

                        if let Some(op) = op {
                            let tacky_op = BinOperatorTAC::tack(op);
                            instructions.push(InstructionTAC::Binary(
                                tacky_op,
                                var.clone(),
                                result.clone(),
                                var.clone(),
                            ));
                        } else {
                            instructions.push(InstructionTAC::Copy(result, var.clone()));
                        }

                        var
                    }
                    _ => panic!("Assignment Wrong"),
                }
            }
        }
    }
}

impl fmt::Debug for InstructionTAC {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unary(op, src, dst) => write!(f, "Unary({:?}, {:?}, {:?})", op, src, dst),
            Self::Binary(op, v1, v2, dst) => {
                write!(f, "({:? } Binary {:?}, {:?}, {:?})", v1, op, v2, dst)
            }
            Self::Return(name) => write!(f, "Return({:?})", name),
            _ => write!(f, "Instruction({:?})", std::mem::discriminant(self)),
            // Self::Copy(src, dst) => write!(f, "Copy({:?})", name),
        }
    }
}

pub fn make_temporary(reg_value: &mut usize) -> String {
    let ret = format!("tmp.{}", reg_value);
    *reg_value += 1;
    ret
}

pub fn get_value(operator: &Type) -> i32 {
    match operator {
        Type::Int(val) => *val,
    }
}

#[derive(Debug, Clone)]
pub enum ValueTAC {
    Constant(i32),
    Var(String),
}

#[derive(Debug)]
pub enum UnOperatorTAC {
    Complement,
    Negate,
    Not,
    Increment,
    Decrement,
}
impl UnOperatorTAC {
    fn tack(operator: &UnOperatorAST) -> UnOperatorTAC {
        match operator {
            UnOperatorAST::Complement => UnOperatorTAC::Complement,
            UnOperatorAST::Negate => UnOperatorTAC::Negate,
            UnOperatorAST::Not => UnOperatorTAC::Not,
            UnOperatorAST::PreDecrement | UnOperatorAST::PostDecrement => UnOperatorTAC::Decrement,
            UnOperatorAST::PreIncrement | UnOperatorAST::PostIncrement => UnOperatorTAC::Increment,
        }
    }
}

#[derive(Debug)]
pub enum BinOperatorTAC {
    Add,
    Sub,
    Mult,
    Div,
    Rem,
    And,
    Or,
    Xor,
    Left,
    Right,
    LogicAnd,
    LogicOr,
    Equal,
    NotEqual,
    Less,
    Great,
    LessEqual,
    GreatEqual,
}
impl BinOperatorTAC {
    fn tack(operator: &BinOperatorAST) -> BinOperatorTAC {
        match operator {
            BinOperatorAST::Add => BinOperatorTAC::Add,
            BinOperatorAST::Sub => BinOperatorTAC::Sub,
            BinOperatorAST::Mult => BinOperatorTAC::Mult,
            BinOperatorAST::Div => BinOperatorTAC::Div,
            BinOperatorAST::Rem => BinOperatorTAC::Rem,
            BinOperatorAST::And => BinOperatorTAC::And,
            BinOperatorAST::Or => BinOperatorTAC::Or,
            BinOperatorAST::Xor => BinOperatorTAC::Xor,
            BinOperatorAST::Left => BinOperatorTAC::Left,
            BinOperatorAST::Right => BinOperatorTAC::Right,
            BinOperatorAST::LogicAnd => BinOperatorTAC::LogicAnd,
            BinOperatorAST::LogicOr => BinOperatorTAC::LogicOr,
            BinOperatorAST::Equal => BinOperatorTAC::Equal,
            BinOperatorAST::NotEqual => BinOperatorTAC::NotEqual,
            BinOperatorAST::Less => BinOperatorTAC::Less,
            BinOperatorAST::Great => BinOperatorTAC::Great,
            BinOperatorAST::LessEqual => BinOperatorTAC::LessEqual,
            BinOperatorAST::GreatEqual => BinOperatorTAC::GreatEqual,
        }
    }
}

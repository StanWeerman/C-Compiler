use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    fmt,
    rc::Rc,
};

use crate::compiler::lexer::token::{Keyword, Operator, Punctuation, Token};

// Check only
pub fn expect(expected: Token, tokens: &mut VecDeque<Token>) {
    if let Some(actual) = tokens.pop_front() {
        if actual != expected {
            panic!(
                "Incorrect token: Expected:'{:?}', Actual:'{:?}'",
                expected, actual
            );
        }
    } else {
        panic!("Sudden end of file");
    }
}

#[derive(Debug)]
pub enum AST {
    Program(FunctionAST),
}

impl AST {
    pub fn parse(tokens: &mut VecDeque<Token>) -> AST {
        let return_value = AST::Program(FunctionAST::parse(tokens));
        if tokens.is_empty() {
            return return_value;
        } else {
            panic!("Expected end of file");
        }
    }

    pub fn resolve(&mut self) -> usize {
        let mut variable_map = HashMap::new();

        match self {
            AST::Program(function) => match function {
                FunctionAST::Function {
                    name,
                    body,
                    ret_type,
                } => {
                    for block in body {
                        match block {
                            BlockItemAST::D(declaration) => declaration.resolve(&mut variable_map),
                            BlockItemAST::S(statement) => statement.resolve(&mut variable_map),
                        }
                    }
                }
            },
        }

        variable_map.len()
    }
}

#[derive(Debug)]
pub enum FunctionAST {
    Function {
        name: IdentifierAST,
        body: Vec<BlockItemAST>,
        ret_type: Type,
    },
}

impl FunctionAST {
    pub fn parse(tokens: &mut VecDeque<Token>) -> FunctionAST {
        let ret_type = Type::parse(tokens);
        let name = IdentifierAST::parse(tokens);
        expect(Token::Punctuation(Punctuation::OpenParenthesis), tokens);
        expect(Token::Keyword(Keyword::Void), tokens);
        expect(Token::Punctuation(Punctuation::CloseParenthesis), tokens);
        expect(Token::Punctuation(Punctuation::OpenBrace), tokens);
        let mut body = Vec::new();
        loop {
            if let Token::Punctuation(Punctuation::CloseBrace) =
                tokens.front().expect("Early End of File")
            {
                tokens.pop_front();
                break;
            } else {
                body.push(BlockItemAST::parse(tokens));
            }
        }
        FunctionAST::Function {
            ret_type,
            name,
            body,
        }
    }
}

// #[derive(Debug)]
pub enum IdentifierAST {
    Identifier(String),
}

impl fmt::Debug for IdentifierAST {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Identifier(name) => write!(f, "'{}'", name),
        }
    }
}

impl IdentifierAST {
    pub fn parse(tokens: &mut VecDeque<Token>) -> IdentifierAST {
        let return_val = if let Some(token) = tokens.pop_front() {
            match token {
                Token::Identifier(name) => IdentifierAST::Identifier(name),
                _ => panic!("Not an Identifier:'{:?}'", token),
            }
        } else {
            panic!("End of file too soon");
        };
        return return_val;
    }

    fn resolve(&mut self, variable_map: &mut HashMap<String, String>, declare: bool) {
        match self {
            IdentifierAST::Identifier(name) => {
                if let Some(unique_name) = variable_map.get(name) {
                    if declare {
                        panic!("Variable Declared Twice {}", name)
                    } else {
                        *name = unique_name.clone();
                        return;
                    }
                } else if !declare {
                    panic!("Undeclared Variable {}", name);
                }
                let unique_name = String::from(format!("{}.{}", name, variable_map.len()));
                variable_map.insert(name.clone(), unique_name.clone());
                *name = unique_name;
            }
        }
    }
}

#[derive(Debug)]
pub enum BlockItemAST {
    S(StatementAST),
    D(DeclarationAST),
}
impl BlockItemAST {
    fn parse(tokens: &mut VecDeque<Token>) -> BlockItemAST {
        match tokens.front().expect("Early End of File") {
            Token::Keyword(Keyword::Int) => BlockItemAST::D(DeclarationAST::parse(tokens)),
            _ => BlockItemAST::S(StatementAST::parse(tokens)),
        }
    }
}

#[derive(Debug)]
pub enum DeclarationAST {
    Declaration {
        name: IdentifierAST,
        init: Option<ExpressionAST>,
    },
}
impl DeclarationAST {
    fn parse(tokens: &mut VecDeque<Token>) -> DeclarationAST {
        let return_val = if let Some(token) = tokens.pop_front() {
            match token {
                Token::Keyword(Keyword::Int) => {
                    let name = IdentifierAST::Identifier(
                        match tokens.front().expect("End of file early") {
                            Token::Identifier(val) => val.clone(),
                            _ => panic!("No Identifier Found"),
                        },
                    );

                    let mut init = None;
                    if let Token::Operator(Operator::Assign(None)) =
                        tokens.get(1).expect("Early End of File")
                    {
                        init = Some(ExpressionAST::parse_expression(tokens, 0));
                    } else {
                        tokens.pop_front(); // Remove Identifier from tokens
                    }
                    DeclarationAST::Declaration { name, init }
                }
                _ => panic!("Uknown Statement"),
            }
        } else {
            panic!();
        };
        expect(Token::Punctuation(Punctuation::Semicolon), tokens);
        return_val
    }
    fn resolve(&mut self, variable_map: &mut HashMap<String, String>) {
        match self {
            DeclarationAST::Declaration { name, init } => {
                name.resolve(variable_map, true);

                if let Some(init) = init {
                    init.resolve(variable_map);
                };
            }
        }
    }
}

#[derive(Debug)]
pub enum StatementAST {
    Return(ExpressionAST),
    Expression(ExpressionAST),
    If {
        condition: ExpressionAST,
        then: Rc<RefCell<StatementAST>>,
        els: Option<Rc<RefCell<StatementAST>>>,
    },
    Null,
}

impl StatementAST {
    pub fn parse(tokens: &mut VecDeque<Token>) -> StatementAST {
        let return_val = if let Some(token) = tokens.front() {
            match token {
                Token::Keyword(Keyword::Return) => {
                    tokens.pop_front().expect("Early end of file");
                    let ret = StatementAST::Return(ExpressionAST::parse_expression(tokens, 0));
                    expect(Token::Punctuation(Punctuation::Semicolon), tokens);
                    ret
                }
                Token::Keyword(Keyword::If) => {
                    tokens.pop_front().expect("Early end of file");
                    expect(Token::Punctuation(Punctuation::OpenParenthesis), tokens);
                    let condition = ExpressionAST::parse_expression(tokens, 0);
                    expect(Token::Punctuation(Punctuation::CloseParenthesis), tokens);
                    StatementAST::If {
                        condition,
                        then: Rc::new(RefCell::new(StatementAST::parse(tokens))),
                        els: if let Token::Keyword(Keyword::Else) =
                            tokens.front().expect("Early end of file")
                        {
                            tokens.pop_front().expect("Early end of file");
                            Some(Rc::new(RefCell::new(StatementAST::parse(tokens))))
                        } else {
                            None
                        },
                    }
                }
                Token::Punctuation(Punctuation::Semicolon) => {
                    expect(Token::Punctuation(Punctuation::Semicolon), tokens);
                    StatementAST::Null
                }
                _ => {
                    let ret = StatementAST::Expression(ExpressionAST::parse_expression(tokens, 0));
                    expect(Token::Punctuation(Punctuation::Semicolon), tokens);
                    ret
                }
            }
        } else {
            panic!();
        };
        return_val
    }
    fn resolve(&mut self, variable_map: &mut HashMap<String, String>) {
        match self {
            StatementAST::Return(exp) => exp.resolve(variable_map),
            StatementAST::Expression(exp) => exp.resolve(variable_map),
            StatementAST::If {
                condition,
                then,
                els,
            } => {
                condition.resolve(variable_map);
                then.borrow_mut().resolve(variable_map);
                if let Some(els) = els {
                    els.borrow_mut().resolve(variable_map);
                }
            }
            _ => {}
        }
    }
}

// #[derive(Debug)]
pub enum ExpressionAST {
    Constant(Type),
    Var(IdentifierAST),
    UnaryOperator(UnOperatorAST, Rc<RefCell<ExpressionAST>>),
    BinaryOperator(
        BinOperatorAST,
        Rc<RefCell<ExpressionAST>>,
        Rc<RefCell<ExpressionAST>>,
    ),
    Assignment(
        Option<BinOperatorAST>,
        Rc<RefCell<ExpressionAST>>,
        Rc<RefCell<ExpressionAST>>,
    ),
    // Condition ? First : Second
    Conditional(
        Rc<RefCell<ExpressionAST>>,
        Rc<RefCell<ExpressionAST>>,
        Rc<RefCell<ExpressionAST>>,
    ),
}

impl fmt::Debug for ExpressionAST {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Constant(val) => write!(f, "Constant({:?})", val),
            Self::Var(identifier) => write!(f, "Var({:?})", identifier),
            Self::UnaryOperator(op, exp) => write!(f, "UnaryOperator({:?}), {:?}", op, exp),
            Self::BinaryOperator(op, left, right) => {
                write!(f, "({:?} UnaryOperator({:?}), {:?})", left, op, right)
            }
            Self::Assignment(op, left, right) => {
                write!(f, "(Assign({:?}) {:?} {:?})", left, op, right)
            }
            Self::Conditional(condition, one, two) => {
                write!(f, "(({:?}) {:?} : {:?})", condition, one, two)
            }
        }
    }
}

impl ExpressionAST {
    pub fn parse_factor(tokens: &mut VecDeque<Token>) -> ExpressionAST {
        let token = tokens.front();
        let token = if token.is_none() {
            panic!("End of file early");
        } else {
            token.unwrap().clone()
        };

        if let Token::Constant(_) = token {
            let inside = Type::parse(tokens);
            return ExpressionAST::Constant(inside);
        } else if let Token::Identifier(_) = token {
            let identifier = IdentifierAST::parse(tokens);
            return ExpressionAST::Var(identifier);
        } else if Token::Operator(Operator::Complement) == token
            || Token::Operator(Operator::Negate) == token
            || Token::Operator(Operator::Not) == token
            || Token::Operator(Operator::Decrement) == token
            || Token::Operator(Operator::Increment) == token
        {
            let op = UnOperatorAST::parse(tokens);
            let inner_exp = Rc::new(RefCell::new(ExpressionAST::parse_expression(tokens, 59)));
            return ExpressionAST::UnaryOperator(op, inner_exp);
        } else if token == Token::Punctuation(Punctuation::OpenParenthesis) {
            tokens.pop_front();
            let inner_exp = ExpressionAST::parse_expression(tokens, 0);
            expect(Token::Punctuation(Punctuation::CloseParenthesis), tokens);
            return inner_exp;
        } else {
            panic!("Malformed Factor: {:?}", tokens);
        }
    }

    pub fn parse_expression(tokens: &mut VecDeque<Token>, min_prec: usize) -> ExpressionAST {
        let mut left = ExpressionAST::parse_factor(tokens);
        let token = tokens.front();
        let mut token = if token.is_none() {
            panic!("End of file early");
        } else {
            token.unwrap().clone()
        };

        while let Token::Operator(op) = &token {
            if op.get_precedence() >= min_prec {
                if let Token::Operator(Operator::Increment) | Token::Operator(Operator::Decrement) =
                    token
                {
                    let op = match op {
                        Operator::Decrement => UnOperatorAST::PostDecrement,
                        Operator::Increment => UnOperatorAST::PostIncrement,
                        _ => panic!(),
                    };
                    tokens.pop_front();
                    return ExpressionAST::UnaryOperator(op, Rc::new(RefCell::new(left)));
                } else if let Token::Operator(Operator::Assign(ref op_ast)) = token {
                    let op_ast = if let Some(op_ast) = op_ast {
                        Some(BinOperatorAST::get_op(op_ast))
                    } else {
                        None
                    };
                    tokens.pop_front();
                    let right = ExpressionAST::parse_expression(tokens, op.get_precedence());
                    left = ExpressionAST::Assignment(
                        op_ast,
                        Rc::new(RefCell::new(left)),
                        Rc::new(RefCell::new(right)),
                    );
                } else if let Token::Operator(Operator::Question) = token {
                    // parse_conditional_middle

                    expect(Token::Operator(Operator::Question), tokens);
                    println!("Tokens: {:?}", tokens);

                    let middle = ExpressionAST::parse_expression(tokens, 1);
                    println!("Tokens: {:?}", tokens);

                    expect(Token::Operator(Operator::Colon), tokens);

                    let right = ExpressionAST::parse_expression(tokens, op.get_precedence());
                    left = ExpressionAST::Conditional(
                        Rc::new(RefCell::new(left)),
                        Rc::new(RefCell::new(middle)),
                        Rc::new(RefCell::new(right)),
                    );
                } else {
                    let op_ast = BinOperatorAST::parse(tokens);

                    let right = ExpressionAST::parse_expression(tokens, op.get_precedence() + 1);
                    left = ExpressionAST::BinaryOperator(
                        op_ast,
                        Rc::new(RefCell::new(left)),
                        Rc::new(RefCell::new(right)),
                    );
                }

                let token_new = tokens.front();
                token = if token_new.is_none() {
                    panic!("End of file early");
                } else {
                    token_new.unwrap().clone()
                };
            } else {
                break;
            }
        }
        left
    }
    fn resolve(&mut self, variable_map: &mut HashMap<String, String>) {
        match self {
            ExpressionAST::Assignment(op, left, right) => {
                if let ExpressionAST::Var(_) = &*left.borrow() {
                } else {
                    panic!("Invalid lvalue {:?}", left)
                }
                left.borrow_mut().resolve(variable_map);
                right.borrow_mut().resolve(variable_map);
            }
            ExpressionAST::Var(name) => name.resolve(variable_map, false),
            ExpressionAST::UnaryOperator(op, expression) => {
                match op {
                    UnOperatorAST::PostDecrement
                    | UnOperatorAST::PostIncrement
                    | UnOperatorAST::PreDecrement
                    | UnOperatorAST::PreIncrement => {
                        if let ExpressionAST::Var(_) = *expression.borrow() {
                        } else {
                            panic!("Inc/Dec applied to nonvar {:?}", self);
                        }
                    }
                    _ => {}
                }
                expression.borrow_mut().resolve(variable_map)
            }
            ExpressionAST::BinaryOperator(_, left, right) => {
                left.borrow_mut().resolve(variable_map);
                right.borrow_mut().resolve(variable_map);
            }
            ExpressionAST::Conditional(condition, first, second) => {
                condition.borrow_mut().resolve(variable_map);
                first.borrow_mut().resolve(variable_map);
                second.borrow_mut().resolve(variable_map);
            }
            _ => {}
        }
    }
}

// #[derive(Debug)]
pub enum Type {
    Int(i32),
}

impl fmt::Debug for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Int(val) => write!(f, "Int({})", val),
        }
    }
}

impl Type {
    pub fn parse(tokens: &mut VecDeque<Token>) -> Type {
        let return_val = if let Some(token) = tokens.pop_front() {
            match token {
                Token::Keyword(Keyword::Int) => Type::Int(0),
                Token::Constant(val) => Type::Int(val),
                _ => panic!("Not a type:'{:?}'", token),
            }
        } else {
            panic!("End of file too soon");
        };
        return return_val;
    }
}

#[derive(Debug)]
pub enum UnOperatorAST {
    Complement,
    Negate,
    Not,
    PreDecrement,
    PreIncrement,
    PostDecrement,
    PostIncrement,
}

impl UnOperatorAST {
    pub fn parse(tokens: &mut VecDeque<Token>) -> UnOperatorAST {
        let return_val = if let Some(token) = tokens.pop_front() {
            match token {
                Token::Operator(Operator::Complement) => UnOperatorAST::Complement,
                Token::Operator(Operator::Negate) => UnOperatorAST::Negate,
                Token::Operator(Operator::Not) => UnOperatorAST::Not,
                Token::Operator(Operator::Decrement) => UnOperatorAST::PreDecrement,
                Token::Operator(Operator::Increment) => UnOperatorAST::PreIncrement,
                _ => panic!("Not a unary operator:'{:?}'", token),
            }
        } else {
            panic!("End of file too soon");
        };
        return return_val;
    }
}

#[derive(Debug)]
pub enum BinOperatorAST {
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

impl BinOperatorAST {
    pub fn parse(tokens: &mut VecDeque<Token>) -> BinOperatorAST {
        let return_val = if let Some(token) = tokens.pop_front() {
            match token {
                Token::Operator(Operator::Negate) => BinOperatorAST::Sub,
                Token::Operator(Operator::Add) => BinOperatorAST::Add,
                Token::Operator(Operator::Mult) => BinOperatorAST::Mult,
                Token::Operator(Operator::Div) => BinOperatorAST::Div,
                Token::Operator(Operator::Rem) => BinOperatorAST::Rem,
                Token::Operator(Operator::And) => BinOperatorAST::And,
                Token::Operator(Operator::Or) => BinOperatorAST::Or,
                Token::Operator(Operator::Xor) => BinOperatorAST::Xor,
                Token::Operator(Operator::Left) => BinOperatorAST::Left,
                Token::Operator(Operator::Right) => BinOperatorAST::Right,
                Token::Operator(Operator::LogicAnd) => BinOperatorAST::LogicAnd,
                Token::Operator(Operator::LogicOr) => BinOperatorAST::LogicOr,
                Token::Operator(Operator::Equal) => BinOperatorAST::Equal,
                Token::Operator(Operator::NotEqual) => BinOperatorAST::NotEqual,
                Token::Operator(Operator::Less) => BinOperatorAST::Less,
                Token::Operator(Operator::Great) => BinOperatorAST::Great,
                Token::Operator(Operator::LessEqual) => BinOperatorAST::LessEqual,
                Token::Operator(Operator::GreatEqual) => BinOperatorAST::GreatEqual,
                _ => panic!("Not a binary operator:'{:?}'", token),
            }
        } else {
            panic!("End of file too soon");
        };
        return return_val;
    }
    pub fn get_op(op: &Operator) -> BinOperatorAST {
        match op {
            Operator::Negate => BinOperatorAST::Sub,
            Operator::Add => BinOperatorAST::Add,
            Operator::Mult => BinOperatorAST::Mult,
            Operator::Div => BinOperatorAST::Div,
            Operator::Rem => BinOperatorAST::Rem,
            Operator::And => BinOperatorAST::And,
            Operator::Or => BinOperatorAST::Or,
            Operator::Xor => BinOperatorAST::Xor,
            Operator::Left => BinOperatorAST::Left,
            Operator::Right => BinOperatorAST::Right,
            Operator::LogicAnd => BinOperatorAST::LogicAnd,
            Operator::LogicOr => BinOperatorAST::LogicOr,
            Operator::Equal => BinOperatorAST::Equal,
            Operator::NotEqual => BinOperatorAST::NotEqual,
            Operator::Less => BinOperatorAST::Less,
            Operator::Great => BinOperatorAST::Great,
            Operator::LessEqual => BinOperatorAST::LessEqual,
            Operator::GreatEqual => BinOperatorAST::GreatEqual,
            _ => panic!("Not a binary operator:'{:?}'", op),
        }
    }
}

use std::{
    collections::VecDeque,
    fmt,
    rc::{Rc, Weak},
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
}

#[derive(Debug)]
pub enum FunctionAST {
    Function {
        name: IdentifierAST,
        body: StatementAST,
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
        let body = StatementAST::parse(tokens);
        expect(Token::Punctuation(Punctuation::CloseBrace), tokens);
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
}

#[derive(Debug)]
pub enum StatementAST {
    Return(ExpressionAST),
}

impl StatementAST {
    pub fn parse(tokens: &mut VecDeque<Token>) -> StatementAST {
        let return_val = if let Some(token) = tokens.pop_front() {
            match token {
                Token::Keyword(Keyword::Return) => {
                    StatementAST::Return(ExpressionAST::parse_expression(tokens, 0))
                }
                _ => panic!("Uknown Statement"),
            }
        } else {
            panic!();
        };
        expect(Token::Punctuation(Punctuation::Semicolon), tokens);
        return_val
    }
}

// #[derive(Debug)]
pub enum ExpressionAST {
    Constant(Type),
    UnaryOperator(UnOperatorAST, Rc<ExpressionAST>),
    BinaryOperator(BinOperatorAST, Rc<ExpressionAST>, Rc<ExpressionAST>),
}

impl fmt::Debug for ExpressionAST {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Constant(val) => write!(f, "Constant({:?})", val),
            Self::UnaryOperator(op, exp) => write!(f, "UnaryOperator({:?}), {:?}", op, exp),
            Self::BinaryOperator(op, left, right) => {
                write!(f, "({:?} UnaryOperator({:?}), {:?})", left, op, right)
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
        } else if Token::Operator(Operator::Complement) == token
            || Token::Operator(Operator::Negate) == token
            || Token::Operator(Operator::Not) == token
        {
            let op = UnOperatorAST::parse(tokens);
            let inner_exp = Rc::new(ExpressionAST::parse_factor(tokens));
            return ExpressionAST::UnaryOperator(op, inner_exp);
        } else if token == Token::Punctuation(Punctuation::OpenParenthesis) {
            tokens.pop_front();
            let inner_exp = ExpressionAST::parse_expression(tokens, 0);
            expect(Token::Punctuation(Punctuation::CloseParenthesis), tokens);
            return inner_exp;
        } else {
            panic!("Malformed Expression")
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
                let op_ast = BinOperatorAST::parse(tokens);
                println!("token: {:?}, Prec: {}", op_ast, op.get_precedence() + 1);

                let right = ExpressionAST::parse_expression(tokens, op.get_precedence() + 1);
                left = ExpressionAST::BinaryOperator(op_ast, Rc::new(left), Rc::new(right));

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
}

impl UnOperatorAST {
    pub fn parse(tokens: &mut VecDeque<Token>) -> UnOperatorAST {
        let return_val = if let Some(token) = tokens.pop_front() {
            match token {
                Token::Operator(Operator::Complement) => UnOperatorAST::Complement,
                Token::Operator(Operator::Negate) => UnOperatorAST::Negate,
                Token::Operator(Operator::Not) => UnOperatorAST::Not,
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
}

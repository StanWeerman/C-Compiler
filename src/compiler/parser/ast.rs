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
                    StatementAST::Return(ExpressionAST::parse(tokens))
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
    UnaryOperator(OperatorAST, Rc<ExpressionAST>),
}

impl fmt::Debug for ExpressionAST {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Constant(val) => write!(f, "Constant({:?})", val),
            Self::UnaryOperator(op, exp) => write!(f, "UnaryOperator({:?}), {:?}", op, exp),
        }
    }
}

impl ExpressionAST {
    pub fn parse(tokens: &mut VecDeque<Token>) -> ExpressionAST {
        let token = tokens.front();
        let token = if token.is_none() {
            panic!("End of file early");
        } else {
            token.unwrap().clone()
        };

        if let Token::Constant(_) = token {
            let inside = Type::parse(tokens);
            return ExpressionAST::Constant(inside);
        } else if let Token::Operator(_) = token {
            let op = OperatorAST::parse(tokens);
            let inner_exp = Rc::new(ExpressionAST::parse(tokens));
            return ExpressionAST::UnaryOperator(op, inner_exp);
        } else if token == Token::Punctuation(Punctuation::OpenParenthesis) {
            tokens.pop_front();
            let inner_exp = ExpressionAST::parse(tokens);
            expect(Token::Punctuation(Punctuation::CloseParenthesis), tokens);
            return inner_exp;
        } else {
            panic!("Malformed Expression")
        }

        // let return_val = if let Some(token) = tokens.pop_front() {
        //     match token {
        //         Token::Constant(val) => {
        //             let inside = Type::get_int(val);
        //             ExpressionAST::Constant(inside)
        //         }
        //         Token::Operator(op) => {
        //             let op = OperatorAST::get_operator(op);
        //             expect(Token::Punctuation(Punctuation::OpenParenthesis), tokens);
        //             let exp = Rc::new(ExpressionAST::parse(tokens));
        //             expect(Token::Punctuation(Punctuation::CloseParenthesis), tokens);
        //             ExpressionAST::UnaryOperator(op, exp)
        //         }
        //         _ => panic!("Not an Expression:'{:?}'", token),
        //     }
        // } else {
        //     panic!("Bad Expression");
        // };
        // return return_val;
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
pub enum OperatorAST {
    Complement,
    Negate,
}

impl OperatorAST {
    pub fn parse(tokens: &mut VecDeque<Token>) -> OperatorAST {
        let return_val = if let Some(token) = tokens.pop_front() {
            match token {
                Token::Operator(Operator::Complement) => OperatorAST::Complement,
                Token::Operator(Operator::Negate) => OperatorAST::Negate,
                _ => panic!("Not an operator:'{:?}'", token),
            }
        } else {
            panic!("End of file too soon");
        };
        return return_val;
    }
}

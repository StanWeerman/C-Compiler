use std::{collections::VecDeque, fmt};

use crate::compiler::lexer::token::{Keyword, Operator, Token};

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
        expect(Token::Operator(Operator::OpenParenthesis), tokens);
        expect(Token::Keyword(Keyword::Void), tokens);
        expect(Token::Operator(Operator::CloseParenthesis), tokens);
        expect(Token::Operator(Operator::OpenBrace), tokens);
        let body = StatementAST::parse(tokens);
        expect(Token::Operator(Operator::CloseBrace), tokens);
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
        expect(Token::Operator(Operator::Semicolon), tokens);
        return_val
    }
}

// #[derive(Debug)]
pub enum ExpressionAST {
    Constant(Type),
}

impl fmt::Debug for ExpressionAST {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Constant(val) => write!(f, "Constant({:?})", val),
        }
    }
}

impl ExpressionAST {
    pub fn parse(tokens: &mut VecDeque<Token>) -> ExpressionAST {
        let return_val = if let Some(token) = tokens.pop_front() {
            match token {
                Token::Constant(val) => {
                    let inside = Type::get_int(val);
                    ExpressionAST::Constant(inside)
                }
                _ => panic!("Not an Expression:'{:?}'", token),
            }
        } else {
            panic!("Bad Expression");
        };
        return return_val;
    }
}

// #[derive(Debug)]
pub enum Type {
    Int(i64),
}

impl fmt::Debug for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Int(val) => write!(f, "Int({})", val),
        }
    }
}

impl Type {
    pub fn get_int(val: i64) -> Type {
        Type::Int(val)
    }
    pub fn parse(tokens: &mut VecDeque<Token>) -> Type {
        let return_val = if let Some(token) = tokens.pop_front() {
            match token {
                Token::Keyword(Keyword::Int) => Type::Int(0),
                _ => panic!("Not a type:'{:?}'", token),
            }
        } else {
            panic!("End of file too soon");
        };
        return return_val;
    }
}

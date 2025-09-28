use std::rc::Rc;

use regex::Regex;

#[derive(Clone, Debug)]
pub enum Token {
    Identifier(String),
    Constant(i32),
    Keyword(Keyword),
    Punctuation(Punctuation),
    Operator(Operator),
    Comment(String),
    BlockCommentStart,
    // BlockCommentEnd,
}

impl PartialEq for Token {
    fn eq(&self, other: &Self) -> bool {
        return if std::mem::discriminant(self) == std::mem::discriminant(other) {
            match self {
                Token::Keyword(keyword) => {
                    if let Token::Keyword(other) = other {
                        keyword == other
                    } else {
                        false
                    }
                }
                Token::Operator(operator) => {
                    if let Token::Operator(other) = other {
                        operator == other
                    } else {
                        false
                    }
                }
                Token::Punctuation(punctuation) => {
                    if let Token::Punctuation(other) = other {
                        punctuation == other
                    } else {
                        false
                    }
                }
                _ => true,
            }
        } else {
            false
        };
    }
}

pub fn new_token(token: &Token, contents: &str) -> Token {
    match token {
        Token::Identifier(_) => Token::Identifier(String::from(contents)),
        Token::Constant(_) => Token::Constant(contents.parse().expect("Not a valid int")),
        Token::Comment(_) => Token::Comment(String::from(contents)),
        _ => token.clone(),
    }
}

pub fn get_regex(token: &Token) -> Regex {
    match token {
        Token::Identifier(_) => Regex::new(r#"[a-zA-Z_]\w*\b"#).unwrap(),
        Token::Constant(_) => Regex::new(r#"[0-9]+\b"#).unwrap(),
        Token::Keyword(k) => match k {
            Keyword::Int => Regex::new(r#"int\b"#).unwrap(),
            Keyword::Void => Regex::new(r#"void\b"#).unwrap(),
            Keyword::Return => Regex::new(r#"return\b"#).unwrap(),
            Keyword::If => Regex::new(r#"if\b"#).unwrap(),
            Keyword::Else => Regex::new(r#"else\b"#).unwrap(),
        },
        Token::Punctuation(p) => match p {
            Punctuation::OpenParenthesis => Regex::new(r#"\("#).unwrap(),
            Punctuation::CloseParenthesis => Regex::new(r#"\)"#).unwrap(),
            Punctuation::OpenBrace => Regex::new(r#"\{"#).unwrap(),
            Punctuation::CloseBrace => Regex::new(r#"\}"#).unwrap(),
            Punctuation::Semicolon => Regex::new(r#"\;"#).unwrap(),
        },
        Token::Operator(o) => match o {
            Operator::Complement => Regex::new(r#"~"#).unwrap(),
            Operator::Negate => Regex::new(r#"-"#).unwrap(),
            Operator::Add => Regex::new(r#"\+"#).unwrap(),
            Operator::Mult => Regex::new(r#"\*"#).unwrap(),
            Operator::Div => Regex::new(r#"\/"#).unwrap(),
            Operator::Rem => Regex::new(r#"\%"#).unwrap(),
            Operator::And => Regex::new(r#"\&"#).unwrap(),
            Operator::Or => Regex::new(r#"\|"#).unwrap(),
            Operator::Xor => Regex::new(r#"\^"#).unwrap(),
            Operator::Left => Regex::new(r#"<<"#).unwrap(),
            Operator::Right => Regex::new(r#">>"#).unwrap(),
            Operator::Not => Regex::new(r#"!"#).unwrap(),
            Operator::LogicAnd => Regex::new(r#"&&"#).unwrap(),
            Operator::LogicOr => Regex::new(r#"\|\|"#).unwrap(),
            Operator::Equal => Regex::new(r#"=="#).unwrap(),
            Operator::NotEqual => Regex::new(r#"!="#).unwrap(),
            Operator::Less => Regex::new(r#"<"#).unwrap(),
            Operator::Great => Regex::new(r#">"#).unwrap(),
            Operator::LessEqual => Regex::new(r#"<="#).unwrap(),
            Operator::GreatEqual => Regex::new(r#">="#).unwrap(),
            Operator::Assign(op) => {
                if let Some(op) = op {
                    match &**op {
                        Operator::Add => Regex::new(r#"\+\="#).unwrap(),
                        Operator::Negate => Regex::new(r#"\-\="#).unwrap(),
                        Operator::Mult => Regex::new(r#"\*\="#).unwrap(),
                        Operator::Div => Regex::new(r#"\/\="#).unwrap(),
                        Operator::Rem => Regex::new(r#"\%\="#).unwrap(),
                        Operator::And => Regex::new(r#"\&\="#).unwrap(),
                        Operator::Or => Regex::new(r#"\|="#).unwrap(),
                        Operator::Xor => Regex::new(r#"\^\="#).unwrap(),
                        Operator::Left => Regex::new(r#"<<\="#).unwrap(),
                        Operator::Right => Regex::new(r#">>\="#).unwrap(),
                        _ => panic!("Invalid Assign Lexed {:?}", op),
                    }
                } else {
                    Regex::new(r#"\="#).unwrap()
                }
            }
            Operator::Increment => Regex::new(r#"\+\+"#).unwrap(),
            Operator::Decrement => Regex::new(r#"--"#).unwrap(),
            Operator::Question => Regex::new(r#"\?"#).unwrap(),
            Operator::Colon => Regex::new(r#":"#).unwrap(),
        },
        Token::Comment(_) => Regex::new(r#"\/\/"#).unwrap(),
        Token::BlockCommentStart => Regex::new(r#"\/\*"#).unwrap(),
        // Token::BlockCommentEnd => Regex::new(r#"\*\/"#).unwrap(),
    }
}

pub fn get_token_regexes() -> Vec<Token> {
    vec![
        // Token::Comment(String::new()),
        // Token::BlockCommentStart,
        // Token::BlockCommentEnd,
        Token::Constant(0),
        Token::Keyword(Keyword::If),
        Token::Keyword(Keyword::Else),
        Token::Keyword(Keyword::Int),
        Token::Keyword(Keyword::Void),
        Token::Keyword(Keyword::Return),
        Token::Operator(Operator::Complement),
        // Compound Assignment
        Token::Operator(Operator::Assign(Some(Rc::new(Operator::Add)))),
        Token::Operator(Operator::Assign(Some(Rc::new(Operator::Negate)))),
        Token::Operator(Operator::Assign(Some(Rc::new(Operator::Mult)))),
        Token::Operator(Operator::Assign(Some(Rc::new(Operator::Div)))),
        Token::Operator(Operator::Assign(Some(Rc::new(Operator::Rem)))),
        Token::Operator(Operator::Assign(Some(Rc::new(Operator::And)))),
        Token::Operator(Operator::Assign(Some(Rc::new(Operator::Or)))),
        Token::Operator(Operator::Assign(Some(Rc::new(Operator::Xor)))),
        Token::Operator(Operator::Assign(Some(Rc::new(Operator::Left)))),
        Token::Operator(Operator::Assign(Some(Rc::new(Operator::Right)))),
        // Operators
        Token::Operator(Operator::Question),
        Token::Operator(Operator::Colon),
        Token::Operator(Operator::Increment),
        Token::Operator(Operator::Decrement),
        Token::Operator(Operator::Negate),
        Token::Operator(Operator::Add),
        Token::Operator(Operator::Mult),
        Token::Operator(Operator::Div),
        Token::Operator(Operator::Rem),
        Token::Operator(Operator::LogicAnd),
        Token::Operator(Operator::LogicOr),
        Token::Operator(Operator::And),
        Token::Operator(Operator::Or),
        Token::Operator(Operator::Xor),
        Token::Operator(Operator::Left),
        Token::Operator(Operator::Right),
        Token::Operator(Operator::Equal),
        Token::Operator(Operator::NotEqual),
        Token::Operator(Operator::LessEqual),
        Token::Operator(Operator::GreatEqual),
        Token::Operator(Operator::Not),
        Token::Operator(Operator::Less),
        Token::Operator(Operator::Great),
        Token::Operator(Operator::Assign(None)),
        Token::Punctuation(Punctuation::OpenParenthesis),
        Token::Punctuation(Punctuation::CloseParenthesis),
        Token::Punctuation(Punctuation::OpenBrace),
        Token::Punctuation(Punctuation::CloseBrace),
        Token::Punctuation(Punctuation::Semicolon),
        Token::Identifier(String::new()),
    ]
}

// impl Token {
//     pub fn get_regex(&self) -> Regex {
//         match self {
//             Token::Identifier(_) => Regex::new(r#"[a-zA-Z_]\w*\b"#).unwrap(),
//             Token::Constant(_) => Regex::new(r#"[0-9]+\b"#).unwrap(),
//             Token::Keyword(k) => k.get_regex(),
//             Token::Operator(o) => o.get_regex(),
//         }
//     }
// }

#[derive(Clone, Debug, PartialEq)]
pub enum Keyword {
    Int,
    Void,
    Return,
    If,
    Else,
}
// impl Keyword {
//     pub fn get_regex(&self) -> Regex {
//         match self {
//             Keyword::Int => Regex::new(r#"int\b"#).unwrap(),
//             Keyword::Void => Regex::new(r#"void\b"#).unwrap(),
//             Keyword::Return => Regex::new(r#"return\b"#).unwrap(),
//         }
//     }
// }

#[derive(Clone, Debug, PartialEq)]
pub enum Punctuation {
    OpenParenthesis,
    CloseParenthesis,
    OpenBrace,
    CloseBrace,
    Semicolon,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Operator {
    Complement,
    Negate,
    Add,
    Mult,
    Div,
    Rem,
    Decrement,
    Increment,
    And,
    Or,
    Xor,
    Left,
    Right,
    Not,
    LogicAnd,
    LogicOr,
    Equal,
    NotEqual,
    Less,
    Great,
    LessEqual,
    GreatEqual,
    Assign(Option<Rc<Operator>>),
    Question,
    Colon,
}

impl Operator {
    pub fn get_precedence(&self) -> usize {
        match self {
            Operator::Add => 45,
            Operator::Negate => 45,
            Operator::Mult => 50,
            Operator::Div => 50,
            Operator::Rem => 50,
            Operator::And => 28,
            Operator::Or => 26,
            Operator::Xor => 27,
            Operator::Left => 40,
            Operator::Right => 40,
            Operator::LogicAnd => 10,
            Operator::LogicOr => 5,
            Operator::Equal => 30,
            Operator::NotEqual => 30,
            Operator::Less => 35,
            Operator::Great => 35,
            Operator::LessEqual => 35,
            Operator::GreatEqual => 35,
            Operator::Assign(_) => 1,
            Operator::Complement | Operator::Not | Operator::Decrement | Operator::Increment => 60,
            Operator::Question => 3,
            _ => 0,
        }
    }
}

// impl Operator {
//     pub fn get_regex(&self) -> Regex {
//         match self {
//             Operator::OpenParenthesis => Regex::new(r#"\("#).unwrap(),
//             Operator::CloseParenthesis => Regex::new(r#"\)"#).unwrap(),
//             Operator::OpenBrace => Regex::new(r#"\{"#).unwrap(),
//             Operator::CloseBrace => Regex::new(r#"\}"#).unwrap(),
//             Operator::Semicolon => Regex::new(r#"\;"#).unwrap(),
//         }
//     }
// }

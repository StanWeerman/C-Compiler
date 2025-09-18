use regex::Regex;

#[derive(Clone, Debug)]
pub enum Token {
    Identifier(String),
    Constant(i32),
    Keyword(Keyword),
    Punctuation(Punctuation),
    Operator(Operator),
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
            Operator::Decrement => Regex::new(r#"--"#).unwrap(),
            Operator::Add => Regex::new(r#"\+"#).unwrap(),
            Operator::Mult => Regex::new(r#"\*"#).unwrap(),
            Operator::Div => Regex::new(r#"\/"#).unwrap(),
            Operator::Rem => Regex::new(r#"\%"#).unwrap(),
        },
    }
}

pub fn get_token_regexes() -> Vec<Token> {
    vec![
        Token::Constant(0),
        Token::Keyword(Keyword::Int),
        Token::Keyword(Keyword::Void),
        Token::Keyword(Keyword::Return),
        Token::Operator(Operator::Complement),
        Token::Operator(Operator::Negate),
        Token::Operator(Operator::Add),
        Token::Operator(Operator::Mult),
        Token::Operator(Operator::Div),
        Token::Operator(Operator::Rem),
        Token::Operator(Operator::Decrement),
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
}

impl Operator {
    pub fn get_precedence(&self) -> usize {
        match self {
            Operator::Add => 45,
            Operator::Negate => 45,
            Operator::Mult => 50,
            Operator::Div => 50,
            Operator::Rem => 50,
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

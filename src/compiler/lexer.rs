pub mod token;

use std::{
    collections::VecDeque,
    fs::{self, File},
    io::{BufRead, BufReader},
};

use regex::Regex;

use crate::compiler::{
    Options,
    lexer::token::{Keyword, Operator, Token, get_regex, get_token_regexes, new_token},
};

pub struct Lexer {}

impl Lexer {
    pub fn new() -> Lexer {
        Lexer {}
    }
    pub fn lex(&mut self, options: &Options) -> VecDeque<Token> {
        let mut tokens = VecDeque::new();
        let mut token_strings = Vec::new();

        let file = File::open(&options.path).expect(&format!(
            "No file found {}",
            &options.path.to_str().unwrap()
        ));

        let reader = BufReader::new(file);

        let token_regexes = get_token_regexes();

        for line in reader.lines() {
            let mut line = line.unwrap();
            while !line.is_empty() || line.len() == 1 {
                // println!("'{}'", line);
                line = String::from(line.trim_start());
                if line.contains(r#"//"#) || line.contains(r#"/*"#) {
                    break;
                }
                let mut error = true;
                for token in &token_regexes {
                    let regex = get_regex(&token);
                    if let Some(m) = regex.find(line.as_str()) {
                        if m.start() == 0 {
                            // println!(
                            //     "First match found by pattern '{}': {:?}",
                            //     regex.as_str(),
                            //     m.as_str()
                            // );
                            tokens.push_back(new_token(token, m.as_str()));
                            token_strings.push(String::from(m.as_str()));
                            line = String::from(line.strip_prefix(m.as_str()).unwrap());
                            error = false;
                            break;
                        }
                    }
                }
                if error {
                    panic!("Uknown Token At {}", line);
                }
            }
        }
        println!("{:?}", token_strings);
        println!("{:?}", tokens);

        fs::remove_file(options.path.with_extension("i")).expect("Couldn't find .i file");

        return tokens;
    }
}

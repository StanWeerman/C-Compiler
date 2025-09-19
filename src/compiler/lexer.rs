pub mod token;

use std::{
    collections::VecDeque,
    fs::{self, File},
    io::{BufRead, BufReader},
};

use crate::compiler::{
    Options,
    lexer::token::{Token, get_regex, get_token_regexes, new_token},
};

pub struct Lexer {}

impl Lexer {
    pub fn new() -> Lexer {
        Lexer {}
    }
    pub fn lex(&mut self, options: &Options) -> VecDeque<Token> {
        let mut tokens = VecDeque::new();
        let mut token_strings = Vec::new();

        let file = File::open(&options.path.with_extension("i")).expect(&format!(
            "No file found {}",
            &options.path.to_str().unwrap()
        ));

        let reader = BufReader::new(file);

        let token_regexes = get_token_regexes();

        let mut block_comment_parsing = false;
        let mut block_comment = String::from("");

        for line in reader.lines() {
            let mut line = line.unwrap();
            while !line.is_empty() || line.len() == 1 {
                line = String::from(line.trim_start());
                // println!("'{}'", line);

                let mut error = true;
                for token in &token_regexes {
                    let regex = get_regex(&token);
                    if let Some(m) = regex.find(line.clone().as_str()) {
                        if m.start() == 0 {
                            // println!(
                            //     "First match found by pattern '{}': {:?}",
                            //     regex.as_str(),
                            //     m.as_str()
                            // );
                            error = false;
                            if block_comment_parsing {
                                if line.contains("*/") {
                                    block_comment += &line[0..line.find("*/").unwrap()];
                                    line = String::from(&line[line.find("*/").unwrap() + 2..]);

                                    // tokens.push_back(Token::Comment(block_comment.clone()));
                                    token_strings.push(String::from(m.as_str()));

                                    block_comment_parsing = false;
                                    block_comment = String::from("");
                                    break;
                                } else {
                                    block_comment += &line;
                                    line.clear();
                                    break;
                                }
                            } else if let Token::Comment(_) = token {
                                // tokens.push_back(new_token(
                                //     token,
                                //     line.strip_prefix(m.as_str()).unwrap(),
                                // ));
                                token_strings
                                    .push(String::from(line.strip_prefix(m.as_str()).unwrap()));
                                line.clear();
                                break;
                            } else if Token::BlockCommentStart == *token {
                                block_comment_parsing = true;
                                if line.contains("*/") {
                                    block_comment += &line[2..line.find("*/").unwrap()];
                                    line = String::from(&line[line.find("*/").unwrap() + 2..]);

                                    // tokens.push_back(Token::Comment(block_comment.clone()));
                                    token_strings.push(String::from(m.as_str()));

                                    block_comment_parsing = false;
                                    block_comment = String::from("");
                                    break;
                                } else {
                                    block_comment += line.strip_prefix(m.as_str()).unwrap();
                                    line.clear();
                                    break;
                                }
                            }

                            tokens.push_back(new_token(token, m.as_str()));
                            token_strings.push(String::from(m.as_str()));
                            line = String::from(line.strip_prefix(m.as_str()).unwrap());
                            break;
                        }
                    }
                }
                if error {
                    panic!("Uknown Token At '{}'", line);
                }
            }
        }

        if options.option.d {
            println!("{:?}", token_strings);
            println!("{:?}", tokens);
        }

        fs::remove_file(options.path.with_extension("i")).expect("Couldn't find .i file");

        return tokens;
    }
}

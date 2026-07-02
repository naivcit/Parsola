// src/lexer.rs

use crate::token::Token;
use std::iter::Peekable;
use std::str::CharIndices;

#[derive(Debug, Clone, PartialEq)]
pub enum LexError {
    MalformedToken,
    UnexpectedChar(char),
}

pub struct Lexer<'a> {
    input: &'a str,
    chars: Peekable<CharIndices<'a>>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input,
            chars: input.char_indices().peekable(),
        }
    }

    pub fn next_token(&mut self) -> Result<Token<'a>, LexError> {
        // 1. Skip any whitespace first
        self.skip_whitespace();

        // 2. Peek at the next character to see if we reached EOF or what kind of token is next
        match self.chars.next() {
            Some((idx, ch)) => {
                match ch {
                    // Symbols
                    ',' => Ok(Token::Comma),
                    ';' => Ok(Token::Semicolon),
                    '(' => Ok(Token::LeftParen),
                    ')' => Ok(Token::RightParen),

                    // Operators (need to peek for multi-character ones!)
                    '=' => Ok(Token::Equals),

                    '>' => {
                        if let Some(&(_, '=')) = self.chars.peek() {
                            // case >=   or just >
                            self.chars.next(); // Consume '='                                                                                                                                                                 
                            Ok(Token::GreaterThanOrEqual)
                        } else {
                            Ok(Token::GreaterThan)
                        }
                    }
                    '<' => {
                        if let Some(&(_, '=')) = self.chars.peek() {
                            // Case <= or <> not equals or <
                            self.chars.next(); // Consume '='                                                                                                                                                                 
                            Ok(Token::LessThanOrEqual)
                        } else if let Some(&(_, '>')) = self.chars.peek() {
                            self.chars.next(); // Consume '>'                                                                                                                                                                 
                            Ok(Token::NotEquals) // SQL standard <>                                                                                                                                                           
                        } else {
                            Ok(Token::LessThan)
                        }
                    }
                    '!' => {
                        if let Some(&(_, '=')) = self.chars.peek() {
                            self.chars.next(); // Consume '='                                                                                                                                                                 
                            Ok(Token::NotEquals) // !=                                                                                                                                                                        
                        } else {
                            Err(LexError::UnexpectedChar('!')) // Lone '!' is invalid in SQL                                                                                                                                  
                        }
                    }

                    // Literals or Identifiers
                    '\'' => {
                        // Start of a string literal! We call our helper
                        let str_val = self.read_string(idx + 1)?;
                        Ok(Token::StringLiteral(str_val))
                    }

                    // What about letters?
                    c if c.is_alphabetic() || c == '_' => {
                        // Start of a keyword or identifier
                        let word = self.read_identifier(idx, c);
                        Ok(self.lookup_identifier(word))
                    }

                    // What about digits?
                    c if c.is_ascii_digit() => {
                        let num_str = self.read_number(idx, c);
                        Ok(Token::NumericLiteral(num_str))
                    }

                    // Unrecognized character!
                    unknown => Err(LexError::UnexpectedChar(unknown)),
                }
            }
            None => Ok(Token::EOF), // End of input
        }
    }

    fn lookup_identifier(&self, word: &'a str) -> Token<'a> {
        if word.eq_ignore_ascii_case("select") {
            Token::Select
        } else if word.eq_ignore_ascii_case("from") {
            Token::From
        } else if word.eq_ignore_ascii_case("where") {
            Token::Where
        } else if word.eq_ignore_ascii_case("insert") {
            Token::Insert
        } else if word.eq_ignore_ascii_case("into") {
            Token::Into
        } else if word.eq_ignore_ascii_case("values") {
            Token::Values
        } else if word.eq_ignore_ascii_case("create") {
            Token::Create
        } else if word.eq_ignore_ascii_case("table") {
            Token::Table
        } else if word.eq_ignore_ascii_case("View") {
            Token::View
        } else if word.eq_ignore_ascii_case("int") {
            Token::Int
        } else if word.eq_ignore_ascii_case("text") {
            Token::Text
        } else if word.eq_ignore_ascii_case("and") {
            Token::And
        } else if word.eq_ignore_ascii_case("or") {
            Token::Or
        } else if word.eq_ignore_ascii_case("null") {
            Token::Null
        } else {
            Token::Identifier(word)
        }
    }

    fn read_identifier(&mut self, start_idx: usize, first_char: char) -> &'a str {
        let mut end_idx = start_idx + first_char.len_utf8(); // add first character                                                                                                                                                                      
        while let Some(&(idx, ch)) = self.chars.peek() {
            if ch.is_alphanumeric() || ch == '_' {
                self.chars.next(); // Consume character                                                                                                                                                       
                end_idx = idx + ch.len_utf8(); // this s for UTF-8 string which is not 1 char                                                                                                                                                        
            } else {
                break;
            }
        }
        &self.input[start_idx..end_idx]
    }

    fn read_number(&mut self, start_idx: usize, first_char: char) -> &'a str {
        let mut end_idx = start_idx + first_char.len_utf8(); // add first character                                                                                                                                                                      
        let mut has_decimal = false;

        while let Some(&(idx, ch)) = self.chars.peek() {
            if ch.is_ascii_digit() {
                self.chars.next(); // consuming character                                                                                                                                                                      
                end_idx = idx + ch.len_utf8();
            } else if ch == '.' && !has_decimal {
                // Peek further to ensure the dot is followed by a digit (e.g. "3." is ok, but "3..." is not)
                has_decimal = true;
                self.chars.next();
                end_idx = idx + ch.len_utf8();
            } else {
                break;
            }
        }
        &self.input[start_idx..end_idx]
    }

    fn read_string(&mut self, start_idx: usize) -> Result<&'a str, LexError> {
        let mut end_idx = start_idx;
        loop {
            match self.chars.next() {
                Some((idx, '\'')) => {
                    // Found the closing quote!
                    // Return the text inside (excluding the closing quote)
                    return Ok(&self.input[start_idx..idx]);
                }
                Some((idx, ch)) => {
                    end_idx = idx + ch.len_utf8();
                }
                None => {
                    // EOF hit before closing quote!
                    return Err(LexError::MalformedToken);
                }
            }
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(&(_, ch)) = self.chars.peek() {
            if ch.is_whitespace() {
                self.chars.next();
            } else {
                break;
            }
        }
    }
}

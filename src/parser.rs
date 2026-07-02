use crate::ast::{ColumnDef, DataType, Expression, LiteralValue, Operator, Projection, Statement};
use crate::lexer::Lexer;
use crate::token::Token;

// For deciding operator's precedence required for expression evaluation
#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub enum Precedence {
    Lowest,
    Or,
    And,
    Comparison, // =, !=, <, >, <=, >=
}

/*
 Note in above ,  Precedence::Lowest < Precedence::Or  evaluates to  true  automatically!
 this is due to the fact that in Rust if we derive  PartialOrd  on an enum,
Rust will compare the variants based on their order of declaration (from top to bottom).
*/

#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    UnexpectedToken(String),
    LexError(String),
}

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    current_token: Token<'a>,
    next_token: Token<'a>,
}

impl<'a> Parser<'a> {
    pub fn new(mut lexer: Lexer<'a>) -> Result<Self, ParseError> {
        let current_token = lexer
            .next_token()
            .map_err(|e| ParseError::LexError(format!("{:?}", e)))?;
        let next_token = lexer
            .next_token()
            .map_err(|e| ParseError::LexError(format!("{:?}", e)))?;
        Ok(Self {
            lexer,
            current_token,
            next_token,
        })
    }

    pub fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        match self.current_token {
            Token::Select => self.parse_select(),
            Token::Create => self.parse_create(),
            Token::Insert => self.parse_insert(),
            _ => Err(ParseError::UnexpectedToken(format!(
                "Expected statement start, got {:?}",
                self.current_token
            ))),
        }
    }

    fn parse_insert(&mut self) -> Result<Statement, ParseError> {
        
        // INSERT INTO users VALUES (1, 'Alice', true);   
        self.expect_peek(Token::Into)?; // Expect next token Into and move past select 

        self.next_token()?; // move past Into
        
         let table_name = match self.current_token {
            Token::Identifier(name) => name.to_string(),
            _ => {
                return Err(ParseError::UnexpectedToken(format!(
                    "Expected table identifier, got {:?}",
                    self.current_token
                )));
            }
        };

        self.expect_peek(Token::Values)?; // Expect next token as values and move past it 

        self.expect_peek(Token::LeftParen)?;  // Expect next token as ( and move past it 
        self.next_token()?;
        
        let mut values = Vec::new();

        loop {                                                                                                                                                                                            
                // 6. Parse literal value                                                                                                                                                                     
                let val = match self.current_token {                                                                                                                                                          
                    Token::NumericLiteral(val) => {                                                                                                                                                           
                        let num = val.parse::<i64>().map_err(|_| {                                                                                                                                            
                            ParseError::UnexpectedToken(format!("Invalid integer literal: {}", val))                                                                                                          
                        })?;                                                                                                                                                                                  
                        LiteralValue::Integer(num)                                                                                                                                                            
                    }                                                                                                                                                                                         
                    Token::StringLiteral(val) => LiteralValue::Text(val.to_string()),                                                                                                                         
                    Token::Identifier(val) if val.eq_ignore_ascii_case("true") => {                                                                                                                           
                        LiteralValue::Boolean(true)                                                                                                                                                           
                    }                                                                                                                                                                                         
                    Token::Identifier(val) if val.eq_ignore_ascii_case("false") => {                                                                                                                          
                        LiteralValue::Boolean(false)                                                                                                                                                          
                    }                                                                                                                                                                                         
                    Token::Null => LiteralValue::Null,                                                                                                                                                        
                    _ => return Err(ParseError::UnexpectedToken(format!(                                                                                                                                      
                        "Expected literal value, got {:?}",                                                                                                                                                   
                        self.current_token                                                                                                                                                                    
                    ))),                                                                                                                                                                                      
                };                                                                                                                                                                                            
                                                                                                                                                                                                              
                values.push(val);                                                                                                                                                                             
                                                                                                                                                                                                              
                // 7. Handle progression                                                                                                                                                                      
                if self.peek_token_is(Token::Comma) {                                                                                                                                                         
                    self.next_token()?; // move to Comma                                                                                                                                                      
                    self.next_token()?; // move to next value                                                                                                                                                 
                } else if self.peek_token_is(Token::RightParen) {                                                                                                                                             
                    self.next_token()?; // move to RightParen                                                                                                                                                 
                    break;                                                                                                                                                                                    
                } else {                                                                                                                                                                                      
                    return Err(ParseError::UnexpectedToken(format!(                                                                                                                                           
                        "Expected ',' or ')' after value, got {:?}",                                                                                                                                          
                        self.next_token                                                                                                                                                                       
                    )));                                                                                                                                                                                      
                }                                                                                                                                                                                             
            }

        if self.peek_token_is(Token::Semicolon) {
            self.next_token()?; // consume seli colon                                                                                                                                                                        
        }

        // Step 6: Assemble the AST node
        Ok(Statement::Insert {
            table : table_name,
            values,
        })

    }

    fn parse_create(&mut self) -> Result<Statement, ParseError> {
        //  CREATE TABLE users (id INT, name TEXT);

        // 2. Expect TABLE and move onto it
        self.expect_peek(Token::Table)?;

        // 3. Move past create
        self.next_token()?;

        let table_name = match self.current_token {
            Token::Identifier(name) => name.to_string(),
            _ => {
                return Err(ParseError::UnexpectedToken(format!(
                    "Expected table identifier, got {:?}",
                    self.current_token
                )));
            }
        };

        self.expect_peek(Token::LeftParen)?;
        self.next_token()?; // move past opening paren
        let mut columns = Vec::new();

        loop {
            // 5. Parse column name
            let col_name = match self.current_token {
                Token::Identifier(name) => name.to_string(),
                _ => {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Expected column identifier, got {:?}",
                        self.current_token
                    )));
                }
            };

            // 6. Move onto data type
            self.next_token()?;
            let data_type = match self.current_token {
                Token::Int => DataType::Integer,
                Token::Text => DataType::Text,
                _ => {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Expected data type, got {:?}",
                        self.current_token
                    )));
                }
            };

            // 7. Push column definition
            columns.push(ColumnDef {
                name: col_name,
                data_type,
            });

            if self.peek_token_is(Token::Comma) {
                self.next_token()?; // move to comma 
                self.next_token()?; // move to next column identifier 
            } else if self.peek_token_is(Token::RightParen) {
                self.next_token()?;
                break;
            } else {
                return Err(ParseError::UnexpectedToken(format!(
                    "Expected ',' or ')' after column definition, got {:?}",
                    self.next_token
                )));
            }
        }

        if self.peek_token_is(Token::Semicolon) {
            self.next_token()?; // consume seli colon                                                                                                                                                                        
        }

        // Step 6: Assemble the AST node
        Ok(Statement::CreateTable {
            name: table_name,
            columns,
        })
    }

    fn next_token(&mut self) -> Result<(), ParseError> {
        // 1. Move next_token to current_token
        self.current_token = self.next_token; // Last turn's next token becomes this turn's current_token                                                                                                                                                            
        // 2. Fetch a new token and update next_token
        self.next_token = self
            .lexer
            .next_token()
            .map_err(|e| ParseError::LexError(format!("{:?}", e)))?;
        // 3. Return Ok(()) to satisfy the return type
        Ok(())
    }

    fn token_precedence(&mut self, token: Token<'a>) -> Precedence {
        match token {
            Token::Or => Precedence::Or,
            Token::And => Precedence::And,
            Token::Equals
            | Token::NotEquals
            | Token::GreaterThan
            | Token::GreaterThanOrEqual
            | Token::LessThan
            | Token::LessThanOrEqual => Precedence::Comparison,
            _ => Precedence::Lowest,
        }
    }

    // A helper to map our Lexer tokens to the AST Operators
    fn token_to_operator(&self, token: Token<'a>) -> Option<Operator> {
        match token {
            Token::Equals => Some(Operator::Equals),
            Token::NotEquals => Some(Operator::NotEquals),
            Token::GreaterThan => Some(Operator::GreaterThan),
            Token::LessThan => Some(Operator::LessThan),
            Token::GreaterThanOrEqual => Some(Operator::GreaterThanOrEqual),
            Token::LessThanOrEqual => Some(Operator::LessThanOrEqual),
            Token::And => Some(Operator::And),
            Token::Or => Some(Operator::Or),
            _ => None,
        }
    }

    //Parsing the left side of the expression
    fn parse_prefix(&mut self) -> Result<Expression, ParseError> {
        match self.current_token {
            Token::Identifier(name) => {
                // Intercept boolean keywords!
                if name.eq_ignore_ascii_case("true") {
                    Ok(Expression::Literal(LiteralValue::Boolean(true)))
                } else if name.eq_ignore_ascii_case("false") {
                    Ok(Expression::Literal(LiteralValue::Boolean(false)))
                } else {
                    Ok(Expression::Identifier(name.to_string()))
                }
            }
            Token::NumericLiteral(val) => {
                let num = val.parse::<i64>().map_err(|_| {
                    ParseError::UnexpectedToken(format!("Invalid integer literal: {}", val))
                })?;
                Ok(Expression::Literal(LiteralValue::Integer(num)))
            }
            Token::StringLiteral(val) => {
                Ok(Expression::Literal(LiteralValue::Text(val.to_string())))
            }
            Token::Null => Ok(Expression::Literal(LiteralValue::Null)),
            _ => Err(ParseError::UnexpectedToken(format!(
                "Expected expression prefix, got {:?}",
                self.current_token
            ))),
        }
    }

    //Prat Parsing loop
    pub fn parse_expression(&mut self, precedence: Precedence) -> Result<Expression, ParseError> {
        let mut left = self.parse_prefix()?;

        // While the next operator has higher precedence (binding power) than the current level:
        // • If the next operator's binding power is greater than our  current_precedence , we consume the operator and
        //  recursively parse the right side by calling  parse_expression(operator_precedence) .
        //• If the next operator's binding power is smaller or equal, we stop and return the  left  expression.

        while precedence < self.peek_precedence() {
            let op_token = self.next_token;
            let op = match self.token_to_operator(op_token) {
                Some(op) => op,
                None => break,
            };

            self.next_token()?; // Advance to the operator                                                                                                                                                
            let next_precedence = self.current_precedence();
            self.next_token()?; // Advance past the operator to the start of the right-hand side                                                                                                          

            let right = self.parse_expression(next_precedence)?;
            left = Expression::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn peek_precedence(&mut self) -> Precedence {
        self.token_precedence(self.next_token)
    }

    fn current_precedence(&mut self) -> Precedence {
        self.token_precedence(self.current_token)
    }

    fn parse_select(&mut self) -> Result<Statement, ParseError> {
        // Step 1: We are currently on Token::Select.
        // We need to advance to get to the first column name (e.g. `id`).
        self.next_token()?;

        // Step 2: Parse projection columns (comma-separated identifiers)
        let mut columns = Vec::new();
        loop {
            match self.current_token {
                Token::Identifier(name) => {
                    columns.push(name.to_string()); // collecting all the identfier columns to a vector                                                                                                                                                
                }
                _ => {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Expected column identifier, got {:?}",
                        self.current_token
                    )));
                }
            }

            // If the next token is a Comma, consume it and advance to the next identifier.
            // Otherwise, we have finished parsing the projection list.
            if self.peek_token_is(Token::Comma) {
                self.next_token()?; // advances current_token to the Comma                                                                                                                                
                self.next_token()?; // advances current_token to the next Identifier                                                                                                                      
            } else {
                break;
            }
        }

        // Step 3: We expect Token::From next. `expect_peek` will check this,
        // consume the From token, and advance the parser.
        self.expect_peek(Token::From)?;

        // Step 4: Advance the parser once more to land on the table name identifier.
        self.next_token()?;
        let table_name = match self.current_token {
            Token::Identifier(name) => name.to_string(),
            _ => {
                return Err(ParseError::UnexpectedToken(format!(
                    "Expected table identifier, got {:?}",
                    self.current_token
                )));
            }
        };

        // Step 5: Optional WHERE clause
        let mut selection = None;
        if self.peek_token_is(Token::Where) {
            self.next_token()?; // Advance to Token::Where                                                                                                                                                
            self.next_token()?; // Advance to the start of the expression                                                                                                                                 
            let expr = self.parse_expression(Precedence::Lowest)?;
            selection = Some(expr);
        }

        // Step 6: Clean up. If the statement ends with a semicolon, consume it.
        if self.peek_token_is(Token::Semicolon) {
            self.next_token()?;
        }

        // Step 6: Assemble the AST node
        Ok(Statement::Select {
            projection: Projection::Columns(columns),
            from: table_name,
            selection,
        })
    }

    fn peek_token_is(&self, tok: Token<'a>) -> bool {
        self.next_token == tok
    }

    fn current_token_is(&self, tok: Token<'a>) -> bool {
        self.current_token == tok
    }

    fn expect_peek(&mut self, expected: Token<'a>) -> Result<(), ParseError> {
        if self.peek_token_is(expected) {
            self.next_token()?; // Advance the parser , like for a case select * and next token expected is from , o if it is from advance parser                                                                                                                                                         
            Ok(())
        } else {
            Err(ParseError::UnexpectedToken(format!(
                "Expected next token to be {:?}, got {:?}",
                expected, self.next_token
            )))
        }
    }
}

pub mod ast;
pub mod lexer;
pub mod parser;
pub mod token;

use crate::lexer::Lexer;
use crate::parser::Parser;

fn test_select() {
    let sql = "SELECT id, title FROM tasks WHERE (priority >= 2 OR status != 'pending') AND active = true;";
    println!("=========================================");
    println!("🔍 Testing SELECT Statement");
    println!("Query: {}", sql);
    println!("-----------------------------------------");

    let lexer = Lexer::new(sql);
    match Parser::new(lexer) {
        Ok(mut parser) => match parser.parse_statement() {
            Ok(ast) => println!("Parsed AST Tree:\n{}", ast.to_tree_string()),
            Err(e) => println!("❌ Parse Error: {:?}", e),
        },
        Err(e) => println!("❌ Parser Initialization Error: {:?}", e),
    }
}

fn test_create_table() {
    let sql = "CREATE TABLE users (id INT, name TEXT);";
    println!("=========================================");
    println!("🛠️ Testing CREATE TABLE Statement");
    println!("Query: {}", sql);
    println!("-----------------------------------------");

    let lexer = Lexer::new(sql);
    match Parser::new(lexer) {
        Ok(mut parser) => match parser.parse_statement() {
            Ok(ast) => println!("Parsed AST Tree:\n{}", ast.to_tree_string()),
            Err(e) => println!("❌ Parse Error: {:?}", e),
        },
        Err(e) => println!("❌ Parser Initialization Error: {:?}", e),
    }
}

fn test_insert() {
    let sql = "INSERT INTO users VALUES (1, 'Alice', true);";
    println!("=========================================");
    println!("📥 Testing INSERT Statement");
    println!("Query: {}", sql);
    println!("-----------------------------------------");

    let lexer = Lexer::new(sql);
    match Parser::new(lexer) {
        Ok(mut parser) => match parser.parse_statement() {
            Ok(ast) => println!("Parsed AST Tree:\n{}", ast.to_tree_string()),
            Err(e) => println!("❌ Parse Error: {:?}", e),
        },
        Err(e) => println!("❌ Parser Initialization Error: {:?}", e),
    }
}

fn main() {
    test_select();
    test_create_table();
    test_insert();
    println!("=========================================");
}

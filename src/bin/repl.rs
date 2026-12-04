use std::io::{self, Write};
use sylva_js::frontend::{Lexer, Parser};

fn main() {
    let stdin = io::stdin();

    loop {
        print!("sylva> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if stdin.read_line(&mut input).is_err() {
            break;
        }

        let trimmed = input.trim();
        if trimmed == "exit" {
            break;
        }
        if trimmed.is_empty() {
            continue;
        }

        let mut lexer = Lexer::new(trimmed);
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);

        match parser.parse_program() {
            Ok(program) => println!("{:#?}", program),
            Err(err) => println!("{}", err),
        }
    }
}
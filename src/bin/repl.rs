use std::io::{self, Write};
use sylva_js::frontend::Lexer;

fn main() {
    println!("lexer");
    let stdin = io::stdin();

    loop {
        print!("lexer> ");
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
        for token in lexer.tokenize() {
            println!("  {:?}", token);
        }
    }
}
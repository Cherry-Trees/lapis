// use crate::lexer::Token;

use crate::source::Source;
use crate::parser::Parser;

pub mod parser;
pub mod ast;
pub mod r#type;
pub mod source;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        panic!("hi");
    }

    let src = Source::new(
        match std::fs::read_to_string(&args[1]) {
            Ok(t) => t,
            Err(_) => {
                println!("Failed to read input file: {}", &args[1]);
                return;
            }
        }
    );

    let mut parser = Parser::new(src.input.as_bytes());
    let ast = parser.stmt();
    dbg!(ast);
}

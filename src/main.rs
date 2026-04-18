// use crate::lexer::Token;

use crate::ast::Ast;
use crate::source::Source;
use crate::parser::Parser;

pub mod parser;
pub mod ast;
pub mod r#type;
pub mod source;
pub mod gm;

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

    match Parser::new(src.input.as_bytes()).parse() {
        Ok(stmts) => {
            for stmt in stmts {
                let mut instrs: Vec<gm::Instruction> = Vec::new();
                stmt.compile(gm::Env::Nil, &mut instrs);
                dbg!(instrs);
            }
        },
        Err(e) => src.handle_parse_error(e),
    }
}

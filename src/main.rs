// use crate::lexer::Token;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use crate::ast::{Ast, Stmt};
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
            let mut state = gm::interp::State::new();
            for stmt in stmts {
                let mut instrs = VecDeque::<gm::Instruction>::new();
                stmt.compile(gm::Env::Nil, &mut instrs);

                if let Stmt::Term(src_name, params, _) = &stmt {
                    if src_name.value == b"main" {
                        state.push_front_instruction(gm::Instruction::Unwind);
                        state.push_front_instruction(gm::Instruction::PushGlobal(*src_name));
                    }

                    state
                        .globals
                        .insert(
                            src_name.value, 
                            Rc::new(RefCell::new(gm::interp::Node::Global(*src_name, params.len(), instrs)))
                        );
                }
            }

            dbg!(state.run());
        },
        Err(e) => src.handle_parse_error(e),
    }
}

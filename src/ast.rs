
use std::collections::VecDeque;

use crate::{gm, source::SourceValue, r#type::Type};

#[derive(Debug)]
pub enum Pattern<'a> {
    Var(SourceValue<&'a [u8]>),
    Constr(SourceValue<&'a [u8]>, Vec<SourceValue<&'a [u8]>>),
    Int(SourceValue<i32>),
    Float(SourceValue<f64>),
    Char(SourceValue<u8>),
    Bool(SourceValue<bool>),
}

#[derive(Debug)]
pub struct Alter<'a> {
    pattern: Pattern<'a>,
    expr: Box<Expr<'a>>
}

#[derive(Debug)]
pub enum Expr<'a> {
    App(Box<Expr<'a>>, Box<Expr<'a>>),
    Var(SourceValue<&'a [u8]>),
    // Constr(SourceValue<&'a str>, Vec<Box<Expr<'a>>>),
    Int(SourceValue<i32>),
    // Float(SourceValue<f64>),
    // Char(SourceValue<u8>),
    // Bool(SourceValue<bool>),

    // Let(SourceValue<&'a str>, Box<Expr<'a>>, Box<Expr<'a>>),
    // Match(Box<Expr<'a>>, Vec<Alter<'a>>)
}

#[derive(Debug)]
pub enum Stmt<'a> {
    Term(
        SourceValue<&'a [u8]>,      // Name
        Vec<SourceValue<&'a [u8]>>, // Parameters
        Box<Expr<'a>>               // Body
    ),
}

pub trait Ast<'a> {
    // fn type_check(&self) -> Type<'a>;
    fn compile(&self, env: gm::Env<'a>, instrs: &mut VecDeque<gm::Instruction<'a>>);
}

impl<'a> Ast<'a> for Expr<'a> {
    fn compile(&self, env: gm::Env<'a>, instrs: &mut VecDeque<gm::Instruction<'a>>) {
        match self {
            Expr::App(left, right) => {
                right.compile(env.clone(), instrs);
                left.compile(gm::Env::Offset(1, Box::new(env)), instrs);
                instrs.push_back(gm::Instruction::MakeApp);
            }
            Expr::Var(src_name) => instrs.push_back(
                match env.get_addr(src_name.value) {
                    Some(addr) => gm::Instruction::Push(addr),
                    _ => gm::Instruction::PushGlobal(*src_name)
                }
            ),
            Expr::Int(src_int) => instrs.push_back(gm::Instruction::PushInt(*src_int))
        }
    }
}

impl<'a> Ast<'a> for Stmt<'a> {
    fn compile(&self, mut env: gm::Env<'a>, instrs: &mut VecDeque<gm::Instruction<'a>>) {
        match self {
            Stmt::Term(_, params, body) => {
                for param in params.iter().rev() {
                    env = gm::Env::Name(param.clone(), Box::new(env))
                }
                
                body.compile(env, instrs);
                instrs.push_back(gm::Instruction::Update(params.len()));
                instrs.push_back(gm::Instruction::Pop(params.len()));
                instrs.push_back(gm::Instruction::Unwind);
            }
        }
    }
}
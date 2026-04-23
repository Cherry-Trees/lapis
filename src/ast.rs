
use std::collections::VecDeque;

use crate::{gm, source::{SourceRange, SourceValue}, r#type::Type};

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
    Unit(SourceRange),
    Let(Option<(SourceValue<&'a [u8]>, Vec<SourceValue<&'a [u8]>>)>, Box<Expr<'a>>, Box<Expr<'a>>),
    // LetGroup(Vec<(SourceValue<&'a [u8]>, Box<Expr<'a>>)>)
    // Match(Box<Expr<'a>>, Vec<Alter<'a>>)
}

#[derive(Debug)]
pub enum Stmt<'a> {
    Def(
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
    fn compile(&self, mut env: gm::Env<'a>, instrs: &mut VecDeque<gm::Instruction<'a>>) {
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
            Expr::Int(src_int) => instrs.push_back(gm::Instruction::PushInt(*src_int)),
            Expr::Let(opt_names, def_expr, in_expr) => {
                if let Some((src_name, src_params)) = opt_names {
                    if !src_params.is_empty() {
                        todo!()
                    }
                    
                    instrs.push_back(gm::Instruction::Alloc(1));
                    env = gm::Env::Name(*src_name, Box::new(env));
                    def_expr.compile(env.clone(), instrs);
                    instrs.push_back(gm::Instruction::Update(0));
                    in_expr.compile(env, instrs);
                    instrs.push_back(gm::Instruction::Slide(1));
                }
                else {
                    todo!()
                }
            }
            _ => todo!()
        }
    }
}

impl<'a> Ast<'a> for Stmt<'a> {
    fn compile(&self, mut env: gm::Env<'a>, instrs: &mut VecDeque<gm::Instruction<'a>>) {
        match self {
            Stmt::Def(_, src_params, body) => {
                for src_param in src_params.iter().rev() {
                    env = gm::Env::Name(src_param.clone(), Box::new(env))
                }

                body.compile(env, instrs);
                instrs.push_back(gm::Instruction::Update(src_params.len()));
                instrs.push_back(gm::Instruction::Pop(src_params.len()));
                instrs.push_back(gm::Instruction::Unwind);
            }
        }
    }
}
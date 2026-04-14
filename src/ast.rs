
use crate::{parser::Parser, source::SourceValue, r#type::Type};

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
        SourceValue<&'a [u8]>,
        Vec<SourceValue<&'a [u8]>>,
        Box<Expr<'a>>
    ),
}

pub trait Ast<'a> {
    fn parse(parser: Parser) -> Self;
    fn type_check(&self) -> Type<'a>;
    fn compile(&self) -> Vec<()>; // Vec<Instruction>
}
use crate::source::SourceValue;

#[derive(Debug)]
pub enum TypeBase<'a> {
    Defn(SourceValue<&'a [u8]>),
    Core(String)
}

#[derive(Debug)]
pub enum Type<'a> {
    Arrow(Box<Type<'a>>, Box<Type<'a>>),
    Base(SourceValue<&'a [u8]>, Vec<Box<Type<'a>>>),
    VarImpl(String),
    VarExpl(SourceValue<&'a [u8]>)
}
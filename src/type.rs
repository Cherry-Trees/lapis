use crate::source::SourceValue;

#[derive(Debug)]
pub enum Type<'a> {
    Arrow(Box<Type<'a>>, Box<Type<'a>>),
    BaseDef(SourceValue<&'a [u8]>, Vec<Box<Type<'a>>>),
    BaseCore(String, Vec<Box<Type<'a>>>),
    VarImpl(String),
    VarExpl(SourceValue<&'a [u8]>)
}

impl<'a> Type<'a> {
   
}
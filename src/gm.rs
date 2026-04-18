use crate::source::SourceValue;

#[derive(Debug, Clone)]
pub enum Env<'a> {
    Offset(usize, Box<Env<'a>>),
    Name(SourceValue<&'a [u8]>, Box<Env<'a>>),
    Nil
}

impl<'a> Env<'a> {
    pub fn get_addr(&self, name: &'a [u8]) -> Option<usize> {
        match self {
            Env::Offset(offset, parent) => Some(offset + parent.get_addr(name)?),
            Env::Name(src, parent) => if name == src.value {
                Some(0)
            } else {
                Some(1 + parent.get_addr(name)?)
            }
            Env::Nil => None
        }
    }
}

#[derive(Debug)]
pub enum Instruction<'a> {
    Unwind,
    Push(usize),
    PushGlobal(SourceValue<&'a [u8]>),
    PushInt(SourceValue<i32>),
    MakeApp,
    Slide(usize),
    Update(usize),
    Pop(usize),
    Alloc(usize),
    Eval,
    Pack(usize),
    Jump, // idk
    Split(usize),
    Print,
    Add
}
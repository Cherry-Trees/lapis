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



#[derive(Debug, Clone, Copy)]
pub enum Instruction<'a> {
    Unwind,
    Push(usize),
    PushGlobal(SourceValue<&'a [u8]>),
    PushInt(SourceValue<i32>),
    MakeApp,
    // Slide(usize),
    Update(usize),
    Pop(usize),
    // Alloc(usize),
    // Eval,
    // Pack(usize),
    // Jump, // idk
    // Split(usize),
    // Print,
    // Add
}

pub mod interp {

    use super::*;
    use crate::source::SourceRange;
    use std::{
        cell::RefCell, collections::{
            HashMap, 
            VecDeque
        }, rc::Rc, str::from_utf8
    };

    #[derive(Debug)]
    pub struct RuntimeError {
        pub msg: String,
        pub range: SourceRange
    }

    #[derive(Debug, Clone)]
    pub enum Node<'a> {
        Int(SourceValue<i32>),
        Global(SourceValue<&'a [u8]>, usize, VecDeque<Instruction<'a>>),
        Data(usize, Vec<Rc<RefCell<Node<'a>>>>),
        App(Rc<RefCell<Node<'a>>>, Rc<RefCell<Node<'a>>>),
        Ind(Rc<RefCell<Node<'a>>>)
    }

    #[derive(Debug)]
    pub struct Scope<'a> {
        pub stack: Vec<Rc<RefCell<Node<'a>>>>,
        pub instrs: VecDeque<Instruction<'a>>
    }

    impl<'a> Scope<'a> {

        pub fn new() -> Self {
            Scope {
                stack: Vec::new(),
                instrs: VecDeque::new()
            }
        }

        pub fn peek_node(&self, count: usize) -> Rc<RefCell<Node<'a>>> {
            self.stack[self.stack.len() - count - 1].clone()
        }

        pub fn peek_node_mut(&mut self, count: usize) -> &mut Rc<RefCell<Node<'a>>> {
            let len = self.stack.len();
            &mut self.stack[len - count - 1]
        }

        pub fn push_node(&mut self, node: Rc<RefCell<Node<'a>>>) {
            self.stack.push(node)
        }

        pub fn pop_node(&mut self) {
            self.stack.pop();
        }

        pub fn push_front_instruction(&mut self, instr: Instruction<'a>) {
            self.instrs.push_front(instr)
        }

        pub fn push_back_instruction(&mut self, instr: Instruction<'a>) {
            self.instrs.push_back(instr)
        }

        pub fn pop_front_instruction(&mut self) {
            self.instrs.pop_front();
        }

        pub fn pop_back_instruction(&mut self) {
            self.instrs.pop_back();
        }

    }

    #[derive(Debug)]
    pub struct State<'a> {
        pub globals: HashMap<&'a [u8], Rc<RefCell<Node<'a>>>>,
        pub scopes: Vec<Scope<'a>>
    }

    impl<'a> State<'a> {

        pub fn new() -> Self {
            State { 
                globals: HashMap::new(), 
                scopes: vec![Scope::new()]
            }
        }

        fn pop_stack(&mut self) {
            self.scopes.pop();
        }

        fn peek_node(&self, count: usize) -> Rc<RefCell<Node<'a>>> {
            self.top_scope().peek_node(count)
        }

        fn peek_node_mut(&mut self, count: usize) -> &mut Rc<RefCell<Node<'a>>> {
            self.top_scope_mut().peek_node_mut(count)
        }

        fn push_node(&mut self, node: Rc<RefCell<Node<'a>>>) {
            self.top_scope_mut().push_node(node)
        }

        fn pop_node(&mut self) {
            self.top_scope_mut().pop_node()
        }

        pub fn push_front_instruction(&mut self, instr: Instruction<'a>) {
            self.top_scope_mut().push_front_instruction(instr)
        }

        pub fn push_back_instruction(&mut self, instr: Instruction<'a>) {
            self.top_scope_mut().push_back_instruction(instr)
        }

        fn pop_front_instruction(&mut self) {
            self.top_scope_mut().pop_front_instruction()
        }

        fn pop_back_instruction(&mut self) {
            self.top_scope_mut().pop_back_instruction()
        }

        fn next_instruction(&self) -> Instruction<'a> {
            *self.top_scope().instrs.front().unwrap()
        }

        fn top_scope(&self) -> &Scope<'a> {
            self.scopes.last().unwrap()
        }

        fn top_scope_mut(&mut self) -> &mut Scope<'a> {
            self.scopes.last_mut().unwrap()
        }

        fn push_int(&mut self, src_int: SourceValue<i32>) {
            self.push_node(Rc::new(RefCell::new(Node::Int(src_int))))
        }

        fn push_global(&mut self, src_name: SourceValue<&'a [u8]>) -> Result<(), RuntimeError> {
            match self.globals.get(src_name.value) {
                Some(node) => {
                    self.push_node(node.clone());
                    Ok(())
                },
                _ => Err(
                    RuntimeError { 
                        msg: String::from("HELLO"), 
                        range: src_name.range 
                    }
                )
            }
        }

        fn push(&mut self, count: usize) {
            self.push_node(self.peek_node(count));
        }

        fn pop(&mut self, count: usize) {
            for _ in 0..count {
                self.pop_node()
            }
        }

        fn make_app(&mut self) {
            let left = self.peek_node(0);
            self.pop_node();
            let right = self.peek_node(0);
            self.pop_node();
            self.push_node(Rc::new(RefCell::new(Node::App(left, right))))
        }

        fn update(&mut self, count: usize) {
            let to = self.peek_node(0);
            self.pop_node();
            let from = self.peek_node(count);
            *from.borrow_mut() = Node::Ind(to);
        }

        fn unwind(&mut self) -> Result<(), RuntimeError> {
            let node = self.peek_node(0);
            match *node.borrow() {
                Node::App(ref left, _) => {
                    self.push_node(left.clone());
                    self.push_front_instruction(Instruction::Unwind);
                }
                Node::Global(ref src_name, ref arity, ref instrs) => {
                    assert!(self.top_scope().stack.len() > *arity); // The (eventual) type checker should ensure this never happens
                    for i in 1..=*arity {
                        *self.peek_node_mut(i - 1) = match *self.peek_node(i).borrow() {
                            Node::App(_, ref right) => right.clone(),
                            _ => return Err(
                                RuntimeError { 
                                    msg: String::from("Not enough applications"), // Same with this
                                    range: src_name.range 
                                }
                            )
                        };
                    }
                    for instr in instrs.iter().rev() {
                        self.push_front_instruction(*instr);
                    }
                }
                Node::Ind(ref next) => {
                    self.pop_node();
                    self.push_node(next.clone());
                    self.push_front_instruction(Instruction::Unwind);
                }
                _ => {
                    if self.scopes.len() > 1 {
                        self.pop_stack();
                        self.push_node(node.clone());
                    }
                }
            }
            Ok(())
        }

        // fn eval(&mut self) {

        // }

        fn step(&mut self) -> Result<(), RuntimeError> {
            let instr = self.next_instruction();
            self.pop_front_instruction();

            match instr {
                Instruction::Unwind => self.unwind(),
                Instruction::Push(offset) => Ok(self.push(offset)),
                Instruction::PushGlobal(src_name) => self.push_global(src_name),
                Instruction::PushInt(src_int) => Ok(self.push_int(src_int)),
                Instruction::MakeApp => Ok(self.make_app()),
                Instruction::Update(count) => Ok(self.update(count)),
                Instruction::Pop(count) => Ok(self.pop(count))
            }
        }

        pub fn run(&mut self) -> Result<Rc<RefCell<Node<'a>>>, RuntimeError> {
            while !self.top_scope().instrs.is_empty() {
                self.step()?;
            }
            Ok(self.peek_node(0))
        }

    }

}
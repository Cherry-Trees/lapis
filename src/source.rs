use crate::parser::ParseError;

#[derive(Debug, Clone, Copy)]
pub struct SourceTrace {
    pub index: usize,
    pub line: usize,
    pub row: usize,
    pub col: usize
}

impl SourceTrace {
    pub fn new() -> Self {
        SourceTrace {
            index: 0,
            line: 0,
            row: 1, 
            col: 1
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SourceRange {
    pub begin: SourceTrace,
    pub end: SourceTrace
}

impl SourceRange {
    pub fn new() -> Self {
        SourceRange { 
            begin: SourceTrace::new(), 
            end: SourceTrace::new() 
        }
    }

    pub fn index_range(&self) -> std::ops::Range<usize> {
        self.begin.index .. self.end.index
    }
}

#[derive(Debug)]
pub struct SourceValue<T> {
    pub value: T,
    pub range: SourceRange
}

impl<T> SourceValue<T> {
    
}

#[derive(Debug)]
pub struct Source {
    pub input: String
}

impl Source {
    pub fn new(input: String) -> Self {
        Source {input}
    }

    pub fn handle_parse_error(&self, err: ParseError) {
        println!("<{}:{}>: \x1b[31;1mparse error\x1b[0m: {}", err.range.begin.row, err.range.begin.col, err.msg);
        println!("\t|");
        print!("      {}\t| ", err.range.begin.row);
        print!("{}", &self.input[err.range.begin.line .. err.range.begin.index]);
        print!("\x1b[31m{}\x1b[0m", &self.input[err.range.begin.index .. err.range.end.index]);
        // print!("{}", &self.input[err.range.end.index .. err.range.end.line]);
        println!();
        print!("\t|");
        for _ in err.range.begin.line ..= err.range.begin.index {
            print!(" ");
        }
        print!("\x1b[31m");
        for _ in err.range.begin.index .. err.range.end.index {
            print!("^");
        }
        println!("\x1b[0m");
    }
}
use crate::{
    ast::{Expr, Stmt}, 
    source::{SourceRange, SourceValue}
};

#[derive(Debug, Clone, Copy)]
pub enum Token<'a> {
    Eof,
    LowerIdent(&'a [u8]),
    UpperIdent(&'a [u8]),

    Int(i32),
    Float(f64),
    Char(u8),
    Bool(bool),

    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,

    Comma,
    Colon,
    Semicolon,
    Arrow,
    Equal,

    Def,
    Enum,
    Struct,
    Let,
    Match
}

#[derive(Debug)]
pub struct ParseError {
    pub msg: String,
    pub range: SourceRange
}

#[derive(Debug)]
pub struct Parser<'a> {
    bytes: &'a [u8],
    range: SourceRange
}

impl<'a> Parser<'a> {

    pub fn new(bytes: &'a [u8]) -> Self {
        Parser { 
            bytes: bytes, 
            range: SourceRange::new()
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Stmt<'a>>, ParseError> {
        let mut stmts = Vec::<Stmt<'a>>::new();
        loop {
            let token = self.peek()?;
            match token.value {
                Token::Eof => break Ok(stmts),
                _ => stmts.push(self.stmt()?),
            }
        }
    }

    fn next_byte(&self) -> Option<u8> {
        Some(*self.bytes.get(self.range.end.index)?)
    }
    
    fn move_byte(&mut self) -> Option<u8> {
        let c = self.next_byte()?;
        match c {
            b'\n' => {
                self.range.end.line = self.range.end.index + 1;
                self.range.end.row += 1;
                self.range.end.col = 1;
            },
            b'\t' => self.range.end.col += 4,
            _ => self.range.end.col += 1
        }

        self.range.end.index += 1;
        Some(c)
    }

    fn move_byte_while(&mut self, pred: impl Fn(u8) -> bool) -> bool {
        loop {
            match self.next_byte() {
                Some(c) => if !pred(c) {
                    break true
                }
                _ => break false
            }
            self.move_byte();
        }
    }

    fn clean(&mut self) -> &mut Self {
        self.move_byte_while(|c| c.is_ascii_whitespace());
        match self.next_byte() {
            Some(b'#') => {
                self.move_byte_while(|c| c != b'\n');
                self.clean()
            },
            _ => self
        }
    }

    fn collect(&mut self) -> &mut Self {
        self.move_byte_while(|c| !c.is_ascii_whitespace());
        self
    }

    fn peek(&mut self) -> Result<SourceValue<Token<'a>>, ParseError> {
        self
            .reset()
            .clean()
            .consume();

        Ok(
            SourceValue { 
                value: match self.move_byte() {
                    Some(c) => match c {
                        b'A'..=b'Z' => {
                            self.move_byte_while(|c| c.is_ascii_alphanumeric());
                            Token::UpperIdent(&self.bytes[self.range.index_range()])
                        },
                        b'a'..=b'z' => {
                            self.move_byte_while(|c| c.is_ascii_alphanumeric());
                            match &self.bytes[self.range.index_range()] {
                                b"def" => Token::Def,
                                b"enum" => Token::Enum,
                                b"struct" => Token::Struct,
                                b"let" => Token::Let,
                                b"match" => Token::Match,
                                _ => Token::LowerIdent(&self.bytes[self.range.index_range()])
                            }
                        },
                        b'0'..=b'9' => {
                            self.move_byte_while(|c| c.is_ascii_digit());
                            Token::Int(
                                unsafe {
                                    std::str::from_utf8_unchecked(&self.bytes[self.range.index_range()])
                                        .parse()
                                        .unwrap()
                                }
                            )
                        },
                        b'(' => Token::LeftParen,
                        b')' => Token::RightParen,
                        b'{' => Token::LeftBrace,
                        b'}' => Token::RightBrace,
                        b',' => Token::Comma,
                        b':' => Token::Colon,
                        b';' => Token::Semicolon,
                        b'=' => Token::Equal,
                        b'-' => {
                            match self.move_byte() {
                                Some(b'>') => Token::Arrow,
                                _ => return Err(
                                    ParseError { 
                                        msg: String::from("Unexpected token"), 
                                        range: {
                                            self.collect();
                                            self.range
                                        }
                                    }
                                )
                            }
                        },
                        _ => return Err(
                            ParseError { 
                                msg: String::from("Unexpected token"), 
                                range: self
                                    .collect()
                                    .range
                            }
                        )
                    }
                    _ => Token::Eof
                }, 
                range: self.range 
            }
        )
    }

    pub fn consume(&mut self) -> &mut Self {
        self.range.begin = self.range.end;
        self
    }

    fn reset(&mut self) -> &mut Self {
        self.range.end = self.range.begin;
        self
    }

    fn stmt(&mut self) -> Result<Stmt<'a>, ParseError> {
        let token = self.peek()?;
        match token.value {
            Token::Def => self
                .consume()
                .def(),
            Token::Enum => todo!(),
            Token::Struct => todo!(),
            _ => return Err(
                ParseError { 
                    msg: String::from("Expected def or type definition"), 
                    range: token.range 
                }
            )
        }
    }

    fn def(&mut self) -> Result<Stmt<'a>, ParseError> {
        let mut token = self.peek()?;
        match token.value {
            Token::LowerIdent(name) => {
                let name_range = token.range.clone();
                self.consume();
                let mut params = Vec::new();
                loop {
                    token = self.peek()?;
                    if let Token::LowerIdent(param) = token.value {
                        params.push(
                            SourceValue {
                                value: param,
                                range: token.range
                            }
                        )
                    }
                    else {
                        break;
                    }
                    self.consume();
                }

                token = self.peek()?;
                if let Token::LeftBrace = token.value {
                    self.consume();
                    let chain_expr = self.expr_chain()?;
                    token = self.peek()?;
                    if let Token::RightBrace = token.value {
                        self.consume();
                        Ok(
                            Stmt::Def(
                                SourceValue {
                                    value: name, 
                                    range: name_range 
                                }, 
                                params, 
                                chain_expr
                            )
                        )
                    }
                    else {
                        Err(
                            ParseError { 
                                msg: String::from("Expected \'}\' at the end of definition"), 
                                range: token.range 
                            }
                        )
                    }
                    
                }
                else {
                    Err(
                        ParseError { 
                            msg: String::from("Expected \'{\' at the start of definition"), 
                            range: token.range 
                        }
                    )
                }
            }
            _ => Err(
                ParseError {
                    msg: String::from("Expected identifier in definition"), 
                    range: token.range 
                }
            )
        }
    }

    fn expr_chain(&mut self) -> Result<Box<Expr<'a>>, ParseError> {
        let mut token = self.peek()?;
        let name = if let Token::Let = token.value {
            token = self
                .consume()
                .peek()?;

            if let Token::LowerIdent(name) = token.value {
                let name_range = token.range;
                token = self
                    .consume()
                    .peek()?;

                let mut params = Vec::new();
                while let Token::LowerIdent(param_name) = token.value {
                    params.push(
                        SourceValue {
                            value: param_name,
                            range: token.range
                        }
                    );
                    token = self
                        .consume()
                        .peek()?;
                }

                if let Token::Equal = token.value {
                    self.consume();
                    Some((
                        SourceValue { value: name, range: name_range },
                        params
                    ))
                }
                else {
                    return Err(
                        ParseError {
                            msg: String::from("Expected \'=\' in let expression"),
                            range: token.range
                        }
                    )
                }
            }
            else {
                return Err(
                    ParseError {
                        msg: String::from("Expected identifier in let expression"),
                        range: token.range
                    }
                )
            }
        }
        else {
            None
        };
        
        let expr = self.expr()?;
        token = self.peek()?;
        if let Token::Semicolon = token.value {
            token = self
                .consume()
                .peek()?;

            Ok(Box::new(Expr::Let(
                name, 
                expr,
                if let Token::RightBrace = token.value {
                    Box::new(Expr::Unit(token.range))
                }
                else {
                    self.expr_chain()?
                }
            )))
        }
        else {
            Ok(expr)
        }
    }

    fn expr(&mut self) -> Result<Box<Expr<'a>>, ParseError> {
        match self.expr_primary()? {
            Some(expr) => self.expr_right(expr),
            _ => Err(
                ParseError { 
                    msg: String::from("Expected expression"), 
                    range: self.peek()?.range 
                }
            )
        }
    }

    fn expr_right(&mut self, mut left: Box<Expr<'a>>) -> Result<Box<Expr<'a>>, ParseError> {
        while let Some(right) = self.expr_primary()? {
            left = Box::new(Expr::App(left, right));
        }
        Ok(left)
    }
    
    fn expr_primary(&mut self) -> Result<Option<Box<Expr<'a>>>, ParseError> {
        let mut token = self.peek()?;
        Ok(
            match token.value {
                Token::Int(int) => {
                    self.consume();
                    Some(Box::new(Expr::Int(SourceValue { value: int, range: token.range })))
                },
                Token::LowerIdent(name) => {
                    self.consume();
                    Some(Box::new(Expr::Var(SourceValue { value: name, range: token.range })))
                },
                Token::LeftParen => {
                    self.consume();
                    let inner_expr = self.expr()?;
                    token = self.peek()?;
                    match token.value {
                        Token::RightParen => self.consume(),
                        _ => return Err(
                            ParseError { 
                                msg: String::from("Expected \')\' in expression"), 
                                range: token.range 
                            }
                        )
                    };
                    Some(inner_expr)
                }
                Token::LeftBrace => {
                    let chain_expr = self
                        .consume()
                        .expr_chain()?;

                    token = self.peek()?;
                    if let Token::RightBrace = token.value {
                        self.consume();
                    }
                    else {
                        return Err(
                            ParseError { 
                                msg: String::from("Expected \'}\' in expression"), 
                                range: token.range 
                            }
                        )
                    }
                    Some(chain_expr)
                },
                _ => None
            }
        )
    }
}
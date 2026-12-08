use crate::ast::*;
use crate::lexer::*;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) {
        self.pos += 1
    }

    fn expect(&mut self, kind: TokenKind) -> Token {
        let token = match self.peek() {
            Some(t) => t.clone(),
            None => panic!("Unexpected end of input, expected {:?}", kind),
        };

        if token.kind == kind {
            self.advance();
            token
        } else {
            panic!("Expected {:?}, found {:?}", kind, token.kind);
        }
    }

    pub fn parse_program(&mut self) -> Program {
        let mut functions = Vec::new();
        while self.peek().is_some() {
            let function = self.parse_function();
            functions.push(function);
        }

        Program { functions }
    }

    fn parse_function(&mut self) -> Function {
        self.expect(TokenKind::Fn);
        let name_token = self.expect(TokenKind::Ident);

        self.expect(TokenKind::LParen);
        // Handle arguments
        self.expect(TokenKind::RParen);

        self.expect(TokenKind::Arrow);
        let return_type = self.expect(TokenKind::Ident);

        self.expect(TokenKind::LBrace);
        let mut statements  = Vec::new();

        while let Some(token) = self.peek() {
            if token.kind == TokenKind::RBrace {
                break;
            }
            statements.push(self.parse_statement());
        }

        self.expect(TokenKind::RBrace);

        Function {
            name: name_token.value.unwrap(),
            return_type: return_type.value.unwrap(),
            body: statements,
        }
    }

    fn parse_statement(&mut self) -> Stmt {
        let kind = self.peek().expect("unexpected end").kind.clone();

        match kind {
            TokenKind::Let => {
                self.expect(TokenKind::Let);
                let name = self.expect(TokenKind::Ident);
                self.expect(TokenKind::Equal);
                let expr = self.parse_comparison();
                self.expect(TokenKind::Semicolon);

                Stmt::Let { name: name.value.unwrap(), value: expr }
            },
            TokenKind::Ident => {
                let name = self.expect(TokenKind::Ident);
                self.expect(TokenKind::Equal);
                let expr = self.parse_comparison();
                self.expect(TokenKind::Semicolon);

                Stmt::Assign { name: name.value.unwrap(), value: expr }
            },
            TokenKind::Return => {
                self.expect(TokenKind::Return);
                let expr = self.parse_comparison();
                self.expect(TokenKind::Semicolon);

                Stmt::Return(expr)
            },
            TokenKind::Print => {
                self.expect(TokenKind::Print);
                let expr = self.parse_comparison();
                self.expect(TokenKind::Semicolon);

                Stmt::Print(expr)
            },
            TokenKind::While => {
                self.expect(TokenKind::While);
                let expr = self.parse_comparison();
                self.expect(TokenKind::LBrace);

                let mut statements = Vec::new();

                while let Some(token) = self.peek() {
                    if token.kind == TokenKind::RBrace {
                        break;
                    }
                    statements.push(self.parse_statement());
                }

                self.expect(TokenKind::RBrace);

                Stmt::While { condition: expr, body: statements }
            }
            TokenKind::For => {
                self.expect(TokenKind::For);
                let name = self.expect(TokenKind::Ident).value.unwrap();
                self.expect(TokenKind::In);

                let start = self.parse_comparison();
                self.expect(TokenKind::Arrow);
                let end =  self.parse_comparison();

                self.expect(TokenKind::LBrace);

                let mut statements = Vec::new();

                while let Some(token) = self.peek() {
                    if token.kind == TokenKind::RBrace {
                        break;
                    }

                    statements.push(self.parse_statement());
                }

                self.expect(TokenKind::RBrace);

                Stmt::For { name, start, end, body: statements }
            }
            TokenKind::If => {
                self.expect(TokenKind::If);
                let expr = self.parse_comparison();
                self.expect(TokenKind::LBrace);

                let mut statements  = Vec::new();

                while let Some(token) = self.peek() {
                    if token.kind == TokenKind::RBrace {
                        break;
                    }
                    statements.push(self.parse_statement());
                }

                self.expect(TokenKind::RBrace);
  
                let else_body = if self.peek().map(|t| t.kind) == Some(TokenKind::Else) {
                    self.expect(TokenKind::Else);
                    self.expect(TokenKind::LBrace);

                    let mut statements = Vec::new();

                    while let Some(token) = self.peek() {
                        if token.kind == TokenKind::RBrace {
                            break;
                        }
                        statements.push(self.parse_statement());
                    }

                    self.expect(TokenKind::RBrace);
                    Some(statements)
                } else {
                    None
                };

                Stmt::If { condition: expr, body: statements, else_body }
            },
            _ => { panic!("Unsupported statement") }
        }
    }

    fn parse_comparison(&mut self) -> Expr {
        let mut left = self.parse_expression();

        while let Some(token) = self.peek() {
            let op = match token.kind {
                TokenKind::EqualEqual => BinaryOp::Eq,
                TokenKind::BangEqual => BinaryOp::Ne,
                TokenKind::LessThan => BinaryOp::Lt,
                TokenKind::LessThanEqual => BinaryOp::Le,
                TokenKind::GreaterThan => BinaryOp::Gt,
                TokenKind::GreaterThanEqual => BinaryOp::Ge,
                _ => break
            };

            self.advance();
            let right = self.parse_expression();
            left = Expr::Binary { left: Box::new(left), op, right: Box::new(right) };
        }

        left
    }

    fn parse_expression(&mut self) -> Expr {
        let mut left = self.parse_term();
    
        while let Some(token) = self.peek() {
            let op = match token.kind {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Sub,
                _ => break
            };
            
            self.advance();
            let right = self.parse_term();
            left = Expr::Binary { left: Box::new(left), op, right: Box::new(right) };
        }

        left
    }

    fn parse_term(&mut self) -> Expr {
        let mut left = self.parse_primary();

        while let Some(token) = self.peek() {
            let op = match token.kind {
                TokenKind::Star => BinaryOp::Mul,
                TokenKind::Slash => BinaryOp::Div,
                _ => break
            };

            self.advance();
            let right = self.parse_primary();
            left = Expr::Binary { left: Box::new(left), op, right: Box::new(right) };
        }

        left
    }

    fn parse_primary(&mut self) -> Expr {
        let kind = self.peek().expect("unexpected end").kind.clone();

        match kind {
            TokenKind::IntLit => {
                let token = self.expect(TokenKind::IntLit);
                let number = token.value.unwrap().parse::<i64>().unwrap();
            
                Expr::IntLit(number)
            },
            TokenKind::Ident => {
                let token = self.expect(TokenKind::Ident);

                Expr::Ident(token.value.unwrap())
            },
            _ => { panic!("Unsupported primary") }
        }
    }
}

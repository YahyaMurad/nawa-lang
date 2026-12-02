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
        self.expect(TokenKind::Return);
        let expr = self.parse_expression();
        self.expect(TokenKind::Semicolon);

        Stmt::Return(expr)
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
        let token = self.expect(TokenKind::IntLit);
        let number = token.value.unwrap().parse::<i64>().unwrap();
    
        Expr::IntLit(number)
    }
}

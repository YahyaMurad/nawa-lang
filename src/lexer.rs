#[derive(Debug, PartialEq, Clone, Copy)]
pub enum TokenKind {
    Fn,
    Return,
    If,
    Else,
    While,
    For,
    In,
    Let,
    Print,
    Ident,
    IntLit,

    LParen,
    RParen,
    LBrace,
    RBrace,
    Semicolon,
    Arrow,

    Plus,
    Minus,
    Star,
    Slash,
    Equal,
    EqualEqual,
    Bang,
    BangEqual,
    LessThan,
    LessThanEqual,
    GreaterThan,
    GreaterThanEqual,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub value: Option<String>,
}

pub fn lex(source: &str) -> Vec<Token> {
    let mut chars = source.chars().peekable();
    let mut tokens = Vec::new();

    while let Some(&c) = chars.peek() {
        match c {
            c if c.is_whitespace() => {
                chars.next();
            }
            c if c.is_alphabetic() => {
                let mut word = String::new();

                while let Some(&c) = chars.peek() {
                    if c.is_alphanumeric() {
                        word.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }

                let (kind, value) = match word.as_str() {
                    "fn" => (TokenKind::Fn, None),
                    "return" => (TokenKind::Return, None),
                    "let" => (TokenKind::Let, None),
                    "print" => (TokenKind::Print, None),
                    "if" => (TokenKind::If, None),
                    "else" => (TokenKind::Else, None),
                    "while" => (TokenKind::While, None),
                    "for" => (TokenKind::For, None),
                    "in" => (TokenKind::In, None),
                    _ => (TokenKind::Ident, Some(word)),
                };

                tokens.push(Token { kind, value });
            }
            c if c.is_ascii_digit() => {
                let mut number = String::new();

                while let Some(&c) = chars.peek() {
                    if c.is_ascii_digit() {
                        number.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }

                tokens.push(Token {
                    kind: TokenKind::IntLit,
                    value: Some(number),
                });
            }
            c @ ('(' | ')' | '{' | '}') => {
                let kind = match c {
                    '(' => TokenKind::LParen,
                    ')' => TokenKind::RParen,
                    '{' => TokenKind::LBrace,
                    '}' => TokenKind::RBrace,
                    _ => unreachable!()
                };

                tokens.push(Token {
                    kind, value: None
                });
                chars.next();
            }
            c @ ('+' | '*' | '/') => {
                let kind = match c {
                    '+' => TokenKind::Plus,
                    '*' => TokenKind::Star,
                    '/' => TokenKind::Slash,
                    _ => unreachable!()
                };

                tokens.push(Token {
                    kind,
                    value: None
                });
                chars.next();
            }
            '>' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    tokens.push(Token {
                        kind: TokenKind::GreaterThanEqual,
                        value: None
                    });
                    chars.next();
                } else {
                    tokens.push(Token {
                        kind: TokenKind::GreaterThan,
                        value: None
                    });
                }
            }
            '<' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    tokens.push(Token {
                        kind: TokenKind::LessThanEqual,
                        value: None
                    });
                    chars.next();
                } else {
                    tokens.push(Token {
                        kind: TokenKind::LessThan,
                        value: None
                    });
                }
            }
            '=' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    tokens.push(Token {
                        kind: TokenKind::EqualEqual,
                        value: None
                    });
                    chars.next();
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Equal,
                        value: None
                    });
                }
            }
            '!' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    tokens.push( Token {
                        kind: TokenKind::BangEqual,
                        value: None
                    });
                    chars.next();
                } else {
                    tokens.push( Token {
                        kind: TokenKind::Bang,
                        value: None
                    });
                }
            }
            '-' => {
                chars.next();
                if chars.peek() == Some(&'>') {
                    tokens.push(Token {
                        kind: TokenKind::Arrow,
                        value: None,
                    });
                    chars.next();
                } else {
                    tokens.push( Token {
                        kind: TokenKind::Minus,
                        value: None
                    });
                }
            }
            ';' => {
                tokens.push(Token {
                    kind: TokenKind::Semicolon,
                    value: None,
                });
                chars.next();
            }
            _ => {
                panic!("Could not parse character: {}", c);
            }
        }
    }

    tokens
}

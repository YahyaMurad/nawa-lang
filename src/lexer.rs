#[derive(Debug, PartialEq, Clone)]
#[allow(dead_code)]
pub enum TokenKind {
    Fn,
    Return,
    Ident,
    IntLit,

    LParen,
    RParen,
    LBrace,
    RBrace,
    Semicolon,
    Arrow,
}

#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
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
            '(' => {
                tokens.push(Token {
                    kind: TokenKind::LParen,
                    value: None,
                });
                chars.next();
            }
            ')' => {
                tokens.push(Token {
                    kind: TokenKind::RParen,
                    value: None,
                });
                chars.next();
            }
            '{' => {
                tokens.push(Token {
                    kind: TokenKind::LBrace,
                    value: None,
                });
                chars.next();
            }
            '}' => {
                tokens.push(Token {
                    kind: TokenKind::RBrace,
                    value: None,
                });
                chars.next();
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
                    panic!(
                        "Unknown character found after '-', found '{:?}', expected '>'",
                        chars.next()
                    );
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

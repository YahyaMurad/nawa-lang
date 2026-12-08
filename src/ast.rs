#[derive(Debug)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge
}

#[derive(Debug)]
pub enum Expr {
    IntLit(i64),
    Ident(String),
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    }
}

#[derive(Debug)]
pub enum Stmt {
    Return(Expr),
    Let {
        name: String,
        value: Expr
    },
    Assign {
        name: String,
        value: Expr,
    },
    Print(Expr),
    If {
        condition: Expr,
        body: Vec<Stmt>,
        else_body: Option<Vec<Stmt>>
    },
    While {
        condition: Expr,
        body: Vec<Stmt>
    },
    For {
        name: String,
        start: Expr,
        end: Expr,
        body: Vec<Stmt>
    }
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
    pub return_type: String,
    pub body: Vec<Stmt>
}

#[derive(Debug)]
pub struct Program {
    pub functions: Vec<Function>
}

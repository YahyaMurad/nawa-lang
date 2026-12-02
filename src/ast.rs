#[derive(Debug)]
pub enum Expr {
    IntLit(i64),
}

#[derive(Debug)]
pub enum Stmt {
    Return(Expr),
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
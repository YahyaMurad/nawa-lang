use crate::ast::*;
use std::collections::HashMap;

pub struct Codegen {
    out: String,
    symbol_table: HashMap<String, i64>,
    stack_offset: i64
}

impl Codegen {
    pub fn new() -> Self {
        Codegen { out: String::new(), symbol_table: HashMap::new(), stack_offset: 0 }
    }

    pub fn generate(&mut self, program: &Program) -> String {
        self.out.push_str("global _start\n");
        self.out.push_str("section .text\n\n");

        self.out.push_str("_start:\n");
        self.out.push_str("    call main\n");
        self.out.push_str("    mov rdi, rax\n");
        self.out.push_str("    mov rax, 60\n");
        self.out.push_str("    syscall\n\n");

        for function in &program.functions {
            self.generate_function(function);
        }

        std::mem::take(&mut self.out)
    }

    fn generate_function(&mut self, function: &Function) {
        self.symbol_table = HashMap::new();
        self.stack_offset = 0;

        self.out.push_str(&format!("{}: \n", function.name));
        self.out.push_str("    push rbp\n");
        self.out.push_str("    mov rbp, rsp\n");

        for stmt in &function.body {
            self.generate_stmt(stmt);
        }
        self.out.push_str("    mov rax, 0\n");
        self.out.push_str("    mov rsp, rbp\n");
        self.out.push_str("    pop rbp\n");
        self.out.push_str("    ret\n");
    }

    fn generate_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let { name, value } => {
                self.generate_expression(value);
                self.out.push_str("    push rax\n");
                self.stack_offset += 8;

                self.symbol_table.insert(name.clone(), self.stack_offset);
            }
            Stmt::Return(expr) => {
                self.generate_expression(expr);
                self.out.push_str("    mov rsp, rbp\n");
                self.out.push_str("    pop rbp\n");
                self.out.push_str("    ret\n");
            },
            _ => { panic!("Unsupported statement type"); }
        }
    }

    fn generate_expression(&mut self, expr: &Expr) {
        match expr {
            Expr::IntLit(n) => {
                self.out.push_str(&format!("    mov rax, {}\n", n))
            },
            Expr::Ident(s) => {
                let offset = self.symbol_table.get(s).unwrap_or_else(|| panic!("Undeclared variable: {}", s));
                self.out.push_str(&format!("    mov rax, [rbp - {}]\n", offset))
            },
            Expr::Binary { left, op, right } => {
                self.generate_expression(left);
                self.out.push_str("    push rax\n");
                self.generate_expression(right);
                self.out.push_str("    mov rbx, rax\n");
                self.out.push_str("    pop rax\n");

                match op {
                    BinaryOp::Add => self.out.push_str("    add rax, rbx\n"),
                    BinaryOp::Sub => self.out.push_str("    sub rax, rbx\n"),
                    BinaryOp::Mul => self.out.push_str("    mul rbx\n"),
                    BinaryOp::Div => self.out.push_str("    cqo\n    idiv rbx\n"),
                    BinaryOp::Eq => {
                        self.out.push_str("    cmp rax, rbx\n");
                        self.out.push_str("    sete al\n");
                        self.out.push_str("    movzx rax, al\n");
                    },
                    BinaryOp::Ne => {
                        self.out.push_str("    cmp rax, rbx\n");
                        self.out.push_str("    setne al\n");
                        self.out.push_str("    movzx rax, al\n");
                    }
                }
            },
            _ => { panic!("Unsupported expression") }
        }
    }

}

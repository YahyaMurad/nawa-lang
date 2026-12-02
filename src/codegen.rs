use crate::ast::*;
pub struct Codegen {
    out: String,
}

impl Codegen {
    pub fn new() -> Self {
        Codegen { out: String::new() }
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
        self.out.push_str(&format!("{}: \n", function.name));

        for stmt in &function.body {
            self.generate_stmt(stmt);
        }
    }

    fn generate_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Return(expr ) => {
                self.generate_expression(expr);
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
                }
            },
            _ => { panic!("Unsupported expression") }
        }
    }

}

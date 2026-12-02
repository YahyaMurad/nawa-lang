use crate::ast::*;

fn generate_expression(expression: &Expr, out: &mut String) {
    match expression {
        Expr::IntLit(n) => out.push_str(&format!("    mov rax, {}\n", n)),
        Expr::Binary { left, op, right } => {
            generate_expression(left, out);
            out.push_str("    push rax\n");
            generate_expression(right, out);
            out.push_str("    mov rbx, rax\n");
            out.push_str("    pop rax\n");
            
            match op {
                BinaryOp::Add => out.push_str("    add rax, rbx\n"),
                BinaryOp::Sub => out.push_str("    sub rax, rbx\n"),
                BinaryOp::Mul => out.push_str("    mul rbx\n"),
                BinaryOp::Div => out.push_str("    cqo\n    idiv rbx\n"),
            }
        }
    }
}

fn generate_statement(statement: &Stmt, out: &mut String) {
    match statement {
        Stmt::Return(expr) => {
            generate_expression(expr, out);
            out.push_str("    ret\n");
        }
    }
}

fn generate_function(function: &Function, out: &mut String) {
    out.push_str(&format!("{}: \n", function.name));

    for stmt in &function.body {
        generate_statement(stmt, out);
    }
}

pub fn generate(program: &Program) -> String {
    let mut out = String::new();
    
    out.push_str("global _start\n");
    out.push_str("section .text\n\n");

    out.push_str("_start:\n");
    out.push_str("    call main\n");
    out.push_str("    mov rdi, rax\n");
    out.push_str("    mov rax, 60\n");
    out.push_str("    syscall\n\n");

    for function in &program.functions {
        generate_function(function, &mut out);
    }

    out
}
use crate::ast::*;

fn generate_expression(expression: &Expr, out: &mut String) {
    match expression {
        Expr::IntLit(n) => out.push_str(&format!("    mov rax, {}\n", n)),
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
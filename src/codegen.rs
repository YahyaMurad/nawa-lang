use crate::ast::*;
use std::collections::HashMap;

pub struct Codegen {
    out: String,
    symbol_table: HashMap<String, i64>,
    stack_offset: i64,
    if_counter: i64,
    while_counter: i64,
    for_counter: i64,
}

impl Codegen {
    pub fn new() -> Self {
        Codegen {
            out: String::new(),
            symbol_table: HashMap::new(),
            stack_offset: 0,
            if_counter: 0,
            while_counter: 0,
            for_counter: 0
        }
    }

    pub fn generate(&mut self, program: &Program) -> String {
        self.out.push_str("global _start\n");
        self.out.push_str("section .text\n\n");

        self.generate_print_int();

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
            Stmt::Assign { name, value } => {
                self.generate_expression(value);
                let offset= self.symbol_table.get(name).expect("Undeclared variable");
                self.out.push_str(&format!("    mov [rbp - {}], rax\n", offset));
            }
            Stmt::Return(expr) => {
                self.generate_expression(expr);
                self.out.push_str("    mov rsp, rbp\n");
                self.out.push_str("    pop rbp\n");
                self.out.push_str("    ret\n");
            }
            Stmt::Print(expr) => {
                self.generate_expression(expr);
                self.out.push_str("    call print_int\n");
            }
            Stmt::While { condition, body } => {
                let while_label = self.while_counter;
                self.while_counter += 1;
                
                self.out.push_str(&format!(".while_start_{}:\n", while_label));

                self.generate_expression(condition);
                self.out.push_str("    cmp rax, 0\n");
                self.out.push_str(&format!("    je .while_end_{}\n", while_label));

                let saved_offset = self.stack_offset;
                let saved_symbols = self.symbol_table.clone();

                for statement in body {
                    self.generate_stmt(statement);
                }

                let block_size = self.stack_offset - saved_offset;
                if block_size > 0 {
                    self.out.push_str(&format!("    add rsp, {}\n", block_size));
                }

                self.stack_offset = saved_offset;
                self.symbol_table = saved_symbols;

                self.out.push_str(&format!("    jmp .while_start_{}\n", while_label));
                self.out.push_str(&format!(".while_end_{}:\n", while_label));
            }
            Stmt::For { name, start, end, body } => {
                let for_label = self.for_counter;
                self.for_counter += 1;

                
                let saved_offset = self.stack_offset;
                let saved_symbols = self.symbol_table.clone();

                self.generate_expression(start);
                self.out.push_str("    push rax\n");
                self.stack_offset += 8;
                self.symbol_table.insert(name.clone(), self.stack_offset);
                let i_offset = self.stack_offset;

                self.out.push_str(&format!(".for_start_{}:\n", for_label));
                
                self.generate_expression(end);
                self.out.push_str(&format!("    cmp [rbp - {}], rax\n", i_offset));
                self.out.push_str(&format!("    jge .for_end_{}\n", for_label));

                let body_offset = self.stack_offset;
                    let body_symbols = self.symbol_table.clone();

                for statement in body {
                    self.generate_stmt(statement);
                }

                let block_size = self.stack_offset - body_offset;
                if block_size > 0 {
                    self.out.push_str(&format!("    add rsp, {}\n", block_size));
                }
                self.stack_offset = body_offset;
                self.symbol_table = body_symbols;
                
                self.out.push_str(&format!("    inc qword [rbp - {}]\n", i_offset));
                self.out.push_str(&format!("    jmp .for_start_{}\n", for_label));
                self.out.push_str(&format!(".for_end_{}:\n", for_label));
                
                
                self.out.push_str("    add rsp, 8\n");
                self.stack_offset = saved_offset;
                self.symbol_table = saved_symbols;
            }
            Stmt::If { condition, body, else_body} => {
                let if_label = self.if_counter;
                self.if_counter += 1;

                self.generate_expression(condition);
                self.out.push_str("     cmp rax, 0\n");
                self.out.push_str(&format!("     je .else_{}\n", if_label));

                let saved_offset = self.stack_offset;
                let saved_symbols = self.symbol_table.clone();
                
                for statement in body {
                    self.generate_stmt(statement);
                }
                
                let block_size = self.stack_offset - saved_offset;
                if block_size > 0 {
                    self.out.push_str(&format!("    add rsp, {}\n", block_size));
                }

                self.stack_offset = saved_offset;
                self.symbol_table = saved_symbols;

                self.out.push_str(&format!("     jmp .end_if_{}\n", if_label));

                self.out.push_str(&format!("    .else_{}:\n", if_label));

                let saved_offset = self.stack_offset;
                let saved_symbols = self.symbol_table.clone();
                if let Some(statements) = else_body {
                    for statement in statements {
                        self.generate_stmt(statement);
                    }
                }
                let block_size = self.stack_offset - saved_offset;
                if block_size > 0 {
                    self.out.push_str(&format!("    add rsp, {}\n", block_size));
                }

                self.stack_offset = saved_offset;
                self.symbol_table = saved_symbols;

                self.out.push_str(&format!("    .end_if_{}:\n", if_label));
            }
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
                    },
                    BinaryOp::Lt => {
                        self.out.push_str("    cmp rax, rbx\n");
                        self.out.push_str("    setl al\n");
                        self.out.push_str("    movzx rax, al\n");
                    },
                    BinaryOp::Le => {
                        self.out.push_str("    cmp rax, rbx\n");
                        self.out.push_str("    setle al\n");
                        self.out.push_str("    movzx rax, al\n");
                    },
                    BinaryOp::Gt => {
                        self.out.push_str("    cmp rax, rbx\n");
                        self.out.push_str("    setg al\n");
                        self.out.push_str("    movzx rax, al\n");
                    },
                    BinaryOp::Ge => {
                        self.out.push_str("    cmp rax, rbx\n");
                        self.out.push_str("    setge al\n");
                        self.out.push_str("    movzx rax, al\n");
                    }
                }
            },
            _ => { panic!("Unsupported expression") }
        }
    }

    fn generate_print_int(&mut self) {
        self.out.push_str("print_int:\n");
        self.out.push_str("    push rbp\n");
        self.out.push_str("    mov rbp, rsp\n");
        self.out.push_str("    sub rsp, 32\n");
        self.out.push_str("    lea rsi, [rbp - 1]\n");
        self.out.push_str("    mov byte [rsi], 10\n");
        self.out.push_str("    mov rcx, 1\n");
        self.out.push_str("    mov r8, rax\n");
        self.out.push_str("    test rax, rax\n");
        self.out.push_str("    jns .convert\n");
        self.out.push_str("    neg rax\n");
        self.out.push_str(".convert:\n");
        self.out.push_str("    mov rbx, 10\n");
        self.out.push_str(".loop:\n");
        self.out.push_str("    xor rdx, rdx\n");
        self.out.push_str("    div rbx\n");
        self.out.push_str("    add dl, '0'\n");
        self.out.push_str("    dec rsi\n");
        self.out.push_str("    mov [rsi], dl\n");
        self.out.push_str("    inc rcx\n");
        self.out.push_str("    test rax, rax\n");
        self.out.push_str("    jnz .loop\n");
        self.out.push_str("    test r8, r8\n");
        self.out.push_str("    jns .write\n");
        self.out.push_str("    dec rsi\n");
        self.out.push_str("    mov byte [rsi], '-'\n");
        self.out.push_str("    inc rcx\n");
        self.out.push_str(".write:\n");
        self.out.push_str("    mov rax, 1\n");
        self.out.push_str("    mov rdi, 1\n");
        self.out.push_str("    mov rdx, rcx\n");
        self.out.push_str("    syscall\n");
        self.out.push_str("    mov rsp, rbp\n");
        self.out.push_str("    pop rbp\n");
        self.out.push_str("    ret\n\n");
    }
}

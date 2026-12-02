mod lexer;
mod ast;
mod parser;
mod codegen;
use std::fs;
use std::process::Command;

fn run(program: &str, args: &[&str]) {
    let status = Command::new(program)
        .args(args)
        .status()
        .unwrap_or_else(|_| panic!("failed to start {}", program));

    if !status.success() {
        panic!("{} failed", program);
    }
}

fn main() {
    let contents = fs::read_to_string("./examples/return_binary_op.nw")
        .expect("Should have been able to read the file");

    let tokens = lexer::lex(&contents);
    println!("{:?}", tokens);

    let mut parser = parser::Parser::new(tokens);
    let program = parser.parse_program();
    println!("{:?}", program);

    let asm = codegen::generate(&program);
    println!("{}", asm);

    fs::write("./examples/build/out.s", &asm).expect("could not write out.s");

    run("nasm", &["-f", "elf64", "./examples/build/out.s", "-o", "./examples/build/out.o"]);
    run("ld", &["./examples/build/out.o", "-o", "./examples/build/out"]);

    let status = Command::new("./examples/build/out")
        .status()
        .expect("failed to run ./out");

    match status.code() {
        Some(code) => println!("exit code: {}", code),
        None => println!("terminated by a signal"),
    }
}
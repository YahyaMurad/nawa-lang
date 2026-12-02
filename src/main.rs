mod lexer;
mod ast;
mod parser;
mod codegen;
use std::env;
use std::fs;
use std::path::Path;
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
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: nawa-lang <file.nw>");
        std::process::exit(1);
    }

    let path = &args[1];
    let name = Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .expect("invalid file name");

    let contents = fs::read_to_string(path)
        .expect("Should have been able to read the file");

    let tokens = lexer::lex(&contents);
    println!("{:?}", tokens);

    let mut parser = parser::Parser::new(tokens);
    let program = parser.parse_program();
    println!("{:?}", program);

    let mut codegen = codegen::Codegen::new();
    let asm = codegen.generate(&program);
    println!("{}", asm);

    fs::create_dir_all("examples/build").expect("could not create build directory");

    let asm_path = format!("examples/build/{}.s", name);
    let obj_path = format!("examples/build/{}.o", name);
    let exe_path = format!("examples/build/{}", name);

    fs::write(&asm_path, &asm).expect("could not write assembly file");

    run("nasm", &["-f", "elf64", asm_path.as_str(), "-o", obj_path.as_str()]);
    run("ld", &[obj_path.as_str(), "-o", exe_path.as_str()]);

    let status = Command::new(&exe_path)
        .status()
        .expect("failed to run the compiled program");

    match status.code() {
        Some(code) => println!("exit code: {}", code),
        None => println!("terminated by a signal"),
    }
}
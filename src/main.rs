mod lexer;
mod ast;
mod parser;
mod codegen;
use std::fs;

fn main() {
    let contents = fs::read_to_string("./examples/return42.nw")
        .expect("Should have been able to read the file");

    let res = lexer::lex(&contents);
    let mut parser = parser::Parser::new(res);
    let program = parser.parse_program();

    println!("{:?}", program);

    let out = codegen::generate(&program);

    fs::write("out.s", &out).expect("could not write out.s");
    println!("{}", out);
}

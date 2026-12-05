# nawa-lang

A small toy compiler written in Rust that turns `.nw` source files into x86-64 assembly.

```
fn main() -> int {
    let x = 5 * 3;
    let y = 1;

    return x - y;
}
```

## Features

- Integer literals and variables (`let x = 5;`)
- Arithmetic: `+`, `-`, `*`, `/`
- Comparisons: `==`, `!=`
- `return` from `main` (becomes the process exit code)
- `print` statement

## Requirements

- Rust (edition 2024)
- `nasm`
- `ld` (GNU binutils)
- Linux x86-64

## Usage

```sh
cargo run -- examples/variable_int.nw
```

This runs the full pipeline:

1. **Lex** the source into tokens
2. **Parse** tokens into an AST
3. **Generate** NASM assembly
4. **Assemble and link** with `nasm` and `ld`
5. **Run** the binary and print its exit code

Build output (`.s`, `.o`, executable) goes to `examples/build/`.

## Project layout

| File             | Purpose                        |
| ---------------- | ------------------------------ |
| `src/lexer.rs`   | Tokenizer                      |
| `src/parser.rs`  | Recursive-descent parser       |
| `src/ast.rs`     | AST types                      |
| `src/codegen.rs` | x86-64 NASM code generator     |
| `src/main.rs`    | CLI driver and build pipeline  |

## Examples

See [`examples/`](examples/) for sample programs covering each feature.

import sys
from pathlib import Path

from .codegen import generate
from .lexer import CompilationException, lex
from .parser import Parser


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit("usage: python -m nawa <file.nw>")

    source = Path(sys.argv[1]).read_text()

    try:
        program = Parser(lex(source)).parse_program()
    except CompilationException as error:
        sys.exit(f"error: {error}")

    Path("out.asm").write_text(generate(program))


if __name__ == "__main__":
    main()
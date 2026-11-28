from .lexer import CompilationException
from .nodes import Function, Integer, Negation


def generate_expression(expr: Integer | Negation) -> str:
    if isinstance(expr, Integer):
        return f"    mov rax, {expr.value}"
    elif isinstance(expr, Negation):
        operand = generate_expression(expr.value)
        return f"{operand}\n    neg rax"
    else:
        raise CompilationException(f"Unknown expression: {expr}")


def generate(function: Function) -> str:
    expression = generate_expression(function.body.value)
    return f"""global _start
section .text
_start:
{expression}
    mov rdi, rax
    mov rax, 60
    syscall
"""
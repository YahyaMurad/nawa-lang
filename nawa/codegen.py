from .lexer import CompilationException, TokenKind
from .nodes import BinaryOp, Function, Integer, Negation


def generate_expression(expr: Integer | Negation) -> str:
    if isinstance(expr, Integer):
        return f"    mov rax, {expr.value}"
    elif isinstance(expr, Negation):
        operand = generate_expression(expr.value)
        return f"{operand}\n    neg rax"
    elif isinstance(expr, BinaryOp):
        rhs = generate_expression(expr.rhs)
        lhs = generate_expression(expr.lhs)
        instruction = "add" if expr.operator == TokenKind.PLUS else "sub"
        
        return f"{rhs}\n    push rax\n{lhs}\n    pop rcx\n    {instruction} rax, rcx"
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
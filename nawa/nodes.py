from __future__ import annotations

from dataclasses import dataclass
from .lexer import TokenKind


@dataclass
class Integer:
    value: int


@dataclass
class Negation:
    value: Expression


@dataclass
class BinaryOp:
    lhs: Expression
    rhs: Expression
    operator: TokenKind


Expression = Integer | Negation | BinaryOp


@dataclass
class Return:
    value: Expression


@dataclass
class Function:
    name: str
    body: Return

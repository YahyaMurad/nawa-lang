from __future__ import annotations

from dataclasses import dataclass


@dataclass
class Integer:
    value: int


@dataclass
class Negation:
    value: Integer | Negation


@dataclass
class Return:
    value: Integer | Negation


@dataclass
class Function:
    name: str
    body: Return

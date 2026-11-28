from dataclasses import dataclass
from enum import Enum, auto


class TokenKind(Enum):
    # keywords
    FN = auto()  # fn
    RETURN = auto()  # return

    # carry a value
    IDENT = auto()  # main, int
    INT = auto()  # 42

    # symbols
    LPAREN = auto()  # (
    RPAREN = auto()  # )
    LBRACE = auto()  # {
    RBRACE = auto()  # }
    SEMICOLON = auto()  # ;
    ARROW = auto()  # ->
    MINUS = auto()  # -
    PLUS = auto()  # +


@dataclass
class Token:
    kind: TokenKind
    value: str | int | None = None


class CompilationException(Exception):
    pass


SYMBOLS = {
    "(": TokenKind.LPAREN,
    ")": TokenKind.RPAREN,
    "{": TokenKind.LBRACE,
    "}": TokenKind.RBRACE,
    ";": TokenKind.SEMICOLON,
    "-": TokenKind.MINUS,
    "+": TokenKind.PLUS
}

KEYWORDS = {
    "fn": TokenKind.FN,
    "return": TokenKind.RETURN,
}

DIGITS = "0123456789"


def is_word_char(char: str) -> bool:
    return char.isascii() and (char.isalnum() or char == "_")


def lex(source: str) -> list[Token]:
    tokens = []
    i = 0

    while i < len(source):
        char = source[i]

        if char.isspace():
            i += 1
        elif source.startswith("->", i):
            tokens.append(Token(TokenKind.ARROW))
            i += 2
        elif char in SYMBOLS:
            tokens.append(Token(SYMBOLS[char]))
            i += 1
        elif char in DIGITS:
            start = i
            while i < len(source) and source[i] in DIGITS:
                i += 1
            tokens.append(Token(TokenKind.INT, int(source[start:i])))
        elif is_word_char(char):
            start = i
            while i < len(source) and is_word_char(source[i]):
                i += 1
            word = source[start:i]
            if word in KEYWORDS:
                tokens.append(Token(KEYWORDS[word]))
            else:
                tokens.append(Token(TokenKind.IDENT, word))
        else:
            raise CompilationException(f"Unexpected character {char!r} at position {i}")

    return tokens

from .lexer import CompilationException, Token, TokenKind
from .nodes import BinaryOp, Expression, Function, Integer, Negation, Return


class Parser:
    def __init__(self, tokens: list[Token]):
        self.tokens = tokens
        self.pos = 0

    def expect(self, kind: TokenKind) -> Token:
        if self.pos == len(self.tokens):
            raise CompilationException(f"Expected {kind.name}, got end of file")

        token = self.tokens[self.pos]
        if token.kind != kind:
            raise CompilationException(f"Expected {kind.name}, got {token.kind.name}")

        self.pos += 1
        return token

    def peek(self) -> Token:
        if self.pos == len(self.tokens):
            raise CompilationException("Expected token, got end of file")

        return self.tokens[self.pos]

    def parse_program(self) -> Function:
        function = self.parse_function()

        if self.pos < len(self.tokens):
            raise CompilationException("Unexpected code after function")
        
        if function.name != "main":
            raise CompilationException("Expected a function named 'main'")

        return function

    def parse_function(self) -> Function:
        self.expect(TokenKind.FN)
        name = self.expect(TokenKind.IDENT).value

        self.expect(TokenKind.LPAREN)
        self.expect(TokenKind.RPAREN)
        self.expect(TokenKind.ARROW)

        return_type = self.expect(TokenKind.IDENT).value
        if return_type != "int":
            raise CompilationException(f"Unknown type '{return_type}'")

        self.expect(TokenKind.LBRACE)
        body = self.parse_return()
        self.expect(TokenKind.RBRACE)
        return Function(name, body)

    def parse_return(self) -> Return:
        self.expect(TokenKind.RETURN)
        value = self.parse_expression()
        self.expect(TokenKind.SEMICOLON)
        return Return(value)

    def parse_expression(self) -> Expression:
        left = self.parse_term()
        
        while self.peek().kind in (TokenKind.PLUS, TokenKind.MINUS):
            operator = self.expect(self.peek().kind)
            right = self.parse_term()
            left = BinaryOp(left, right, operator.kind)

        return left


    def parse_term(self) -> Expression:
        curr = self.peek()

        if curr.kind == TokenKind.MINUS:
            self.expect(TokenKind.MINUS)
            operand = self.parse_term()
            return Negation(operand)
        elif curr.kind == TokenKind.INT:
            token = self.expect(TokenKind.INT)
            return Integer(token.value)
        else:
            raise CompilationException("Expected expression")

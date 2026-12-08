#!/usr/bin/env python3
"""Throwaway check of the statement grammar proposed in ADR-0002 / ADR-0003.

NOT compiler source and not a reference implementation. It is a small
recogniser (accept / reject plus error position) written only so that the
corner-case table in ADR-0002 is observed rather than asserted, and so that
the claim "the draft grammar rejects examples/factorial.vtx" can be reproduced.

Two modes:
  draft     grammar.ebnf read literally: every line break is a NEWLINE token
            and NEWLINE is legal only where the grammar says `terminator`.
  proposed  ADR-0002 D1-D5 with the ADR-0003 token rules.

Usage: VTX-001-grammar-check.py <path to examples/factorial.vtx>
"""
import re
import sys

KEYWORDS = {"fn", "let", "mut", "if", "else", "while", "return", "true",
            "false", "i64", "Bool"}
OPERATORS = ["->", "==", "!=", "<=", ">=", "&&", "||", "(", ")", "{", "}", ",",
             ":", ";", "=", "<", ">", "+", "-", "*", "/", "%", "!"]
ENDS_STATEMENT = {"id", "int", "true", "false", "i64", "Bool", ")"}
TOKEN = re.compile(r"[A-Za-z_][A-Za-z0-9_]*|[0-9]+")


class Reject(Exception):
    pass


def lex(source, mode):
    """Return a list of (kind, line, column)."""
    raw, line, col, i, depth = [], 1, 1, 0, 0
    while i < len(source):
        ch = source[i]
        if ch == "\n":
            raw.append(("NL", line, col, depth))
            i, line, col = i + 1, line + 1, 1
        elif ch in " \t":
            i, col = i + 1, col + 1
        elif source.startswith("//", i):
            while i < len(source) and source[i] != "\n":
                i += 1
        else:
            match = TOKEN.match(source, i)
            if match:
                text = match.group()
                kind = (text if text in KEYWORDS
                        else "int" if text[0].isdigit() else "id")
            else:
                text = next((op for op in OPERATORS
                             if source.startswith(op, i)), None)
                if text is None:
                    raise Reject(f"{line}:{col}: invalid token")
                kind = text
            depth += (kind == "(") - (kind == ")" and depth > 0)
            raw.append((kind, line, col, depth))
            i, col = i + len(text), col + len(text)
    if mode == "draft":
        return [(k, ln, c) for k, ln, c, _ in raw] + [("EOF", line, col)]
    real = [t for t in raw if t[0] != "NL"]
    out = []
    for index, (kind, ln, c, depth_after) in enumerate(real):
        out.append(("TERM" if kind == ";" else kind, ln, c))
        last = index + 1 == len(real)
        if (kind in ENDS_STATEMENT and depth_after == 0
                and (last or real[index + 1][1] > ln)):
            out.append(("TERM", ln, c + 1))        # D1
    return out + [("EOF", line, col)]


class Parser:
    def __init__(self, tokens, mode):
        self.tokens, self.pos, self.mode = tokens, 0, mode

    def peek(self, ahead=0):
        return self.tokens[min(self.pos + ahead, len(self.tokens) - 1)][0]

    def fail(self, message):
        _, line, col = self.tokens[self.pos]
        raise Reject(f"{line}:{col}: {message}")

    def eat(self, kind):
        if self.peek() != kind:
            self.fail(f"expected `{kind}`, found `{self.peek()}`")
        self.pos += 1

    def program(self):
        while self.peek() != "EOF":
            self.function()

    def function(self):
        self.eat("fn"); self.eat("id"); self.eat("(")
        if self.peek() != ")":
            self.param()
            while self.peek() == ",":
                self.eat(","); self.param()
        self.eat(")"); self.eat("->"); self.type(); self.block()

    def param(self):
        self.eat("id"); self.eat(":"); self.type()

    def type(self):
        if self.peek() not in ("i64", "Bool"):
            self.fail("expected a type")
        self.pos += 1

    def block(self):
        self.eat("{")
        while self.peek() != "}":
            self.statement()
        self.eat("}")

    def end(self):
        terminators = ("TERM",) if self.mode == "proposed" else (";", "NL")
        if self.peek() in terminators:
            self.pos += 1
        elif self.peek() != "}":                      # D2 / BEFORE_BLOCK_END
            self.fail("missing statement terminator")

    def statement(self):
        kind = self.peek()
        if kind == "let":
            self.eat("let")
            if self.peek() == "mut":
                self.eat("mut")
            self.eat("id")
            if self.peek() == ":":
                self.eat(":"); self.type()
            self.eat("="); self.expression(); self.end()
        elif kind == "return":
            self.eat("return"); self.expression(); self.end()
        elif kind == "if":
            self.if_statement()
        elif kind == "while":
            self.eat("while"); self.expression(); self.block()
        elif kind == "id" and self.peek(1) == "=":
            self.eat("id"); self.eat("="); self.expression(); self.end()
        elif kind == "TERM":
            self.fail("empty statement")              # D3
        else:
            start = self.pos
            is_call = self.expression()
            if self.mode == "proposed" and not is_call:
                self.pos = start
                self.fail("only a call may be used as a statement")   # D4
            self.end()

    def if_statement(self):
        self.eat("if"); self.expression(); self.block()
        if self.peek() == "else":
            self.eat("else")
            if self.mode == "proposed" and self.peek() == "if":
                self.if_statement()                   # D5
            else:
                self.block()

    def expression(self, level=0):
        """Parse one expression; return True if it is exactly a call."""
        levels = [("||",), ("&&",), ("==", "!="), ("<", "<=", ">", ">="),
                  ("+", "-"), ("*", "/", "%")]
        if level == len(levels):
            return self.unary()
        is_call = self.expression(level + 1)
        while self.peek() in levels[level]:
            self.pos += 1
            self.expression(level + 1)
            is_call = False
        return is_call

    def unary(self):
        if self.peek() in ("-", "!"):
            self.pos += 1
            self.unary()
            return False
        return self.primary()

    def primary(self):
        kind = self.peek()
        if kind in ("int", "true", "false"):
            self.pos += 1
            return False
        if kind == "id":
            self.pos += 1
            if self.peek() != "(":
                return False
            self.eat("(")
            if self.peek() != ")":
                self.expression()
                while self.peek() == ",":
                    self.eat(","); self.expression()
            self.eat(")")
            return True
        if kind == "(":
            self.eat("("); self.expression(); self.eat(")")
            return False
        self.fail(f"expected an expression, found `{kind}`")


def check(source, mode):
    try:
        Parser(lex(source, mode), mode).program()
        return "accept"
    except Reject as error:
        return f"reject at {error}"


def body(*lines):
    return "fn main() -> i64 {\n" + "\n".join(lines) + "\nreturn 0\n}\n"


CASES = [
    ("{ return 1 } on one line", "fn main() -> i64 { return 1 }\n"),
    ("let a = 1 let b = 2", body("let a = 1 let b = 2")),
    ("x = a + / b", body("x = a +", "b")),
    ("x = a / + b", body("x = a", "+ b")),
    ("x = a / - b", body("x = a", "- b")),
    ("return / x", "fn main() -> i64 {\nreturn\nx\n}\n"),
    ("let x = / 5", body("let x =", "5")),
    ("f(a, / b)", body("f(a,", "b)")),
    ("f / (a)", body("f", "(a)")),
    ("if c / {", body("if c", "{ return 1 }")),
    ("fn f() -> i64 / {", "fn main() -> i64\n{ return 1 }\n"),
    ("} / else {", body("if c { return 1 }", "else { return 2 }")),
    ("else / {", body("if c { return 1 } else", "{ return 2 }")),
    ("x = 1; then line break", body("x = 1;")),
    ("x = 1;;", body("x = 1;;")),
    ("a line holding only ;", body("x = 1", ";")),
    ("x = 1 // note", body("x = 1 // note")),
    ("f(a, b,)", body("f(a, b,)")),
    ("else if chain", body("if a { return 1 } else if b { return 2 } else { return 3 }")),
    ("1 + 2 as a statement", body("1 + 2")),
    ("f(1) as a statement", body("f(1)")),
    ("multi-line parameter list", "fn f(\na: i64,\nb: i64\n) -> i64 { return a }\n"),
    ("if c { } return 2", "fn main() -> i64 { if c { } return 2 }\n"),
]


def main():
    with open(sys.argv[1], encoding="utf-8") as handle:
        factorial = handle.read()
    print(f"draft grammar,    factorial.vtx: {check(factorial, 'draft')}")
    print(f"proposed grammar, factorial.vtx: {check(factorial, 'proposed')}")
    for name, source in CASES:
        print(f"proposed  {name:26} {check(source, 'proposed')}")


if __name__ == "__main__":
    main()

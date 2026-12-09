#!/usr/bin/env python3
"""Differential corpus for the VTX-006 parser.

Usage, from the repository root:

    python3 -I docs/handoffs/evidence/VTX-006-parser-differential.py <output directory>

Writes four files to the output directory:

    programs.txt          6000 sources, one per line, each line break written
                          as the two characters backslash and n
    programs.expected     "accept" or "reject <line>:<column>" for each, from
                          the recogniser written for ADR-0002
                          (VTX-001-grammar-check.py, mode "proposed")
    expressions.txt       4000 expressions, one per line
    expressions.expected  each expression with every operator application in
                          parentheses and every written pair of parentheses as
                          square brackets, from the level-by-level expression
                          grammar of the same recogniser

The programs are generated from the grammar and then damaged by up to three
random token edits and by random line breaks, so that most of them are
rejected and the rejections are spread over the whole grammar. The generator
is seeded, so the corpus is reproducible.

The Rust side is a temporary test in `compiler/parser/tests/`, not committed:
for each line of programs.txt it prints "accept" or "reject <position of the
diagnostic>", and for each line of expressions.txt it prints `shape(line)`
from the test helpers. The two pairs of files must be identical.

Both parsers have the same author. This guards against slips in the Rust
parser, not against a shared misreading of the specification.
"""
import importlib.util
import pathlib
import random
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
REFERENCE = HERE / "VTX-001-grammar-check.py"
OUT = pathlib.Path(sys.argv[1])
spec = importlib.util.spec_from_file_location("reference", REFERENCE)
reference = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reference)

rng = random.Random(20261208)
NAMES = ["x", "y", "f", "main", "n"]
BINARY = ["||", "&&", "==", "!=", "<", "<=", ">", ">=", "+", "-", "*", "/", "%"]
ALL = ["fn", "let", "mut", "if", "else", "while", "return", "true", "false",
       "i64", "Bool", "x", "f", "0", "7", "(", ")", "{", "}", ",", ":", ";",
       "->", "=", "\n"] + BINARY + ["!"]


def expression(depth):
    roll = rng.random()
    if depth <= 0 or roll < 0.30:
        return [rng.choice(NAMES + ["0", "7", "42", "true", "false"])]
    if roll < 0.55:
        return expression(depth - 1) + [rng.choice(BINARY)] + expression(depth - 1)
    if roll < 0.70:
        return [rng.choice(["-", "!"])] + expression(depth - 1)
    if roll < 0.85:
        return ["("] + expression(depth - 1) + [")"]
    args = []
    for index in range(rng.randrange(0, 3)):
        args += ([","] if index else []) + expression(depth - 1)
    return [rng.choice(NAMES), "("] + args + [")"]


def end():
    return [rng.choice(["\n", "\n", ";", ";\n"])]


def block(depth):
    out = ["{"]
    if rng.random() < 0.5:
        out.append("\n")
    for _ in range(rng.randrange(0, 4)):
        out += statement(depth)
    return out + ["}"]


def statement(depth):
    roll = rng.random()
    if roll < 0.25:
        head = ["let"] + (["mut"] if rng.random() < 0.4 else []) + [rng.choice(NAMES)]
        if rng.random() < 0.4:
            head += [":", rng.choice(["i64", "Bool"])]
        return head + ["="] + expression(3) + end()
    if roll < 0.45:
        return [rng.choice(NAMES), "="] + expression(3) + end()
    if roll < 0.60:
        return ["return"] + expression(3) + end()
    if roll < 0.70:
        return [rng.choice(NAMES), "("] + expression(2) + [")"] + end()
    if depth <= 0:
        return ["return"] + expression(2) + end()
    if roll < 0.85:
        out = ["if"] + expression(2) + block(depth - 1)
        while rng.random() < 0.3:
            out += ["else", "if"] + expression(2) + block(depth - 1)
        if rng.random() < 0.5:
            out += ["else"] + block(depth - 1)
        return out + [rng.choice(["\n", " "])]
    return ["while"] + expression(2) + block(depth - 1) + [rng.choice(["\n", " "])]


def function():
    params = []
    for index in range(rng.randrange(0, 3)):
        params += ([","] if index else []) + [rng.choice(NAMES), ":", rng.choice(["i64", "Bool"])]
    return ["fn", rng.choice(NAMES), "("] + params + [")", "->", rng.choice(["i64", "Bool"])] + block(2) + ["\n"]


def edit(tokens):
    tokens = list(tokens)
    for _ in range(rng.choice([0, 1, 1, 1, 2, 3])):
        if not tokens:
            break
        at = rng.randrange(len(tokens))
        kind = rng.randrange(5)
        if kind == 0:
            del tokens[at]
        elif kind == 1:
            tokens.insert(at, tokens[at])
        elif kind == 2 and at + 1 < len(tokens):
            tokens[at], tokens[at + 1] = tokens[at + 1], tokens[at]
        elif kind == 3:
            tokens[at] = rng.choice(ALL)
        else:
            tokens.insert(at, rng.choice(ALL))
    return tokens


def text(tokens):
    out = []
    for token in tokens:
        out.append(token)
        if not token.endswith("\n"):
            out.append("\n" if rng.random() < 0.04 else " ")
    return "".join(out)


class Shape(reference.Parser):
    """The reference expression grammar, returning the test rendering."""

    def expression(self, level=0):
        levels = [("||",), ("&&",), ("==", "!="), ("<", "<=", ">", ">="),
                  ("+", "-"), ("*", "/", "%")]
        if level == len(levels):
            return self.unary()
        left = self.expression(level + 1)
        while self.peek() in levels[level]:
            operator = self.peek()
            self.pos += 1
            left = f"({left} {operator} {self.expression(level + 1)})"
        return left

    def unary(self):
        if self.peek() in ("-", "!"):
            operator = self.peek()
            self.pos += 1
            return f"({operator}{self.unary()})"
        return self.primary()

    def primary(self):
        kind = self.peek()
        word = self.words[self.pos]
        if kind in ("int", "true", "false"):
            self.pos += 1
            return word
        if kind == "id":
            self.pos += 1
            if self.peek() != "(":
                return word
            self.eat("(")
            args = []
            if self.peek() != ")":
                args.append(self.expression())
                while self.peek() == ",":
                    self.eat(",")
                    args.append(self.expression())
            self.eat(")")
            return f"{word}({', '.join(args)})"
        self.eat("(")
        inner = self.expression()
        self.eat(")")
        return f"[{inner}]"


def shape(tokens):
    source = " ".join(tokens)
    parser = Shape(reference.lex(source, "proposed"), "proposed")
    parser.words = tokens + ["", ""]
    rendered = parser.expression()
    assert parser.peek() == "TERM", (source, parser.peek())
    return source, rendered


with open(OUT / "programs.txt", "w") as cases, open(OUT / "programs.expected", "w") as expected:
    count = 0
    while count < 6000:
        tokens = []
        for _ in range(rng.randrange(1, 4)):
            tokens += function()
        source = text(edit(tokens))
        cases.write(source.replace("\n", "\\n") + "\n")
        verdict = reference.check(source, "proposed")
        expected.write(("accept" if verdict == "accept" else "reject " + verdict.split(": ")[0].removeprefix("reject at ")) + "\n")
        count += 1

with open(OUT / "expressions.txt", "w") as cases, open(OUT / "expressions.expected", "w") as expected:
    for _ in range(4000):
        source, rendered = shape(expression(rng.choice([2, 3, 4, 5, 6])))
        cases.write(source + "\n")
        expected.write(rendered + "\n")

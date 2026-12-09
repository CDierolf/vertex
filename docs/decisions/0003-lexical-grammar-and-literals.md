# ADR-0003 — Lexical grammar and integer literals
Status: Accepted
Date: 2026-12-07 (proposed), 2026-12-08 (accepted)
Authors: Claude (Claude Code; coordinator, VTX-001 primary)
Reviewers: ChatGPT (scoped static review of pull request #3; final disposition at `c4dc513`, no remaining blocking finding)
Decision authority (owner or delegated agents): delegated agents, Claude and ChatGPT (GOVERNANCE.md, "Delegated engineering authority")
Decision evidence (PR and reviewed SHA): proposed in pull request #3, reviewed at `c4dc513`; acceptance is the independent review and merge of pull request #8, at the SHA recorded in that review
Supersedes: none

## Context
`docs/specification/grammar.ebnf` uses `identifier`, `integer` and `NEWLINE` without defining them. `docs/specification/language-v0.1.md` gives one sentence: "UTF-8 source, ASCII identifiers in v0.1, whitespace and // line comments", a list of reserved words, and "Integer literals range 0 through i64 max; special-case minimum negative literal or reject it explicitly pending ADR."

The lexer (VTX-004) cannot be written, and "malformed token/overflow tests" cannot be specified, until these are fixed:

- which characters may start and continue an identifier, and whether `_` alone is one;
- the form of an integer literal: leading zeros, digit separators, radix prefixes, a literal that runs into letters (`123abc`);
- what counts as whitespace and as a line break (`\r\n`, a lone `\r`, tabs, a byte-order mark);
- where non-ASCII text may appear;
- the complete token list;
- the minimum negative literal, which the specification explicitly defers to an ADR.

## Requirements
- Every byte sequence is either a defined token sequence or a defined error with a position.
- Nothing accepted in v0.1 should need to change meaning later.

## Alternatives
For the minimum negative literal `-9223372036854775808`:

- **(a) Reject.** A literal above `9223372036854775807` is always an error. The value is written `-9223372036854775807 - 1`.
- **(b) Special case.** The literal `9223372036854775808` is accepted only as the direct operand of unary minus (the Java rule). `-(9223372036854775808)` is still an error.
- **(c) Wide literal.** Lex literals up to 2^63 and let negation wrap. Makes `9223372036854775808` on its own a value that silently reads as negative.

For leading zeros: accept `007` as decimal 7 (Rust), or reject it (Python 3).

For `_` alone: an ordinary identifier, or reserved.

## Decision
- **L1 — Encoding.** Source is UTF-8. Invalid UTF-8 is an error. Code points above U+007F may appear only inside comments; anywhere else they are an invalid token. A leading byte-order mark is therefore an error.
- **L2 — Whitespace and line breaks.** Whitespace is space (U+0020) and horizontal tab (U+0009). A line break is `\n` or `\r\n`. A `\r` not followed by `\n`, and every other control character, is an invalid token.
- **L3 — Comments.** `//` up to, but not including, the next line break. Any other code point may appear inside a comment; L2's restrictions apply outside comments. No block comments. A comment is not a token and does not affect terminator insertion (ADR-0002).
- **L4 — Identifiers.** `[A-Za-z_][A-Za-z0-9_]*`, case-sensitive, excluding reserved words. The single character `_` is reserved and is not an identifier.
- **L5 — Reserved words.** Exactly the specification's list: `fn let mut if else while return true false i64 Bool`. No words are reserved for future use.
- **L6 — Integer literals.** `0`, or a nonzero decimal digit followed by decimal digits. No sign, separators, prefixes or suffixes. A literal with a leading zero (`007`) is an error. A digit sequence directly followed by a letter or `_` (`123abc`, `1_000`) is one invalid token. The value must be at most `9223372036854775807`; a larger literal is an error reported by the lexer, and its span is the literal alone.
- **L7 — Minimum negative literal.** Alternative (a): rejected. `-9223372036854775808` is the unary minus applied to an out-of-range literal and reports the L6 error.
- **L8 — Tokens.** Longest match. Punctuation and operators: `( ) { } , : ; -> = == != < <= > >= + - * / % ! && ||`. A single `&` or `|` is an invalid token.

Lexical productions to add to `grammar.ebnf`:

```ebnf
identifier = ( letter | "_" ), { letter | digit | "_" } ;   (* not a reserved word, not "_" alone *)
integer    = "0" | nonzero_digit, { digit } ;               (* value <= 9223372036854775807 *)
letter     = "A".."Z" | "a".."z" ;
digit      = "0".."9" ;
nonzero_digit = "1".."9" ;
```

- **L9 — Type name spelling.** The type names stay `i64` and `Bool` in v0.1, as the starter kit spelled them. One is lower-case and one capitalised, and the future-syntax documents continue the mix (`i64`, `Bool`, `String`, `UUID`). Whether to make them uniform is left open: nothing in the bootstrap depends on it, a rename is a one-token change today, and it becomes a breaking change only after a release that promises compatibility. It must be settled before such a release.

## Rationale
- Rejecting the minimum literal needs no special case in the lexer, the parser or constant handling, and the value stays expressible. The conformance cases that need it (overflow wrapping, the division trap) can all be written with `-9223372036854775807 - 1`. The decision can be revisited when other integer widths arrive and literal typing has to be designed anyway.
- Rejecting leading zeros and a lone `_` keeps both free for a later meaning (octal or a clearer error; a wildcard pattern) without ever breaking a v0.1 program.
- Reserving no future keywords is consistent with ROADMAP.md, which says compatibility guarantees need their own ADR. v0.1 promises none.

## Consequences and risks
- Files saved by editors that add a byte-order mark are rejected with an invalid-token error at 1:1. Accepting and ignoring one leading mark is a one-line relaxation if it is wanted later.
- `-9223372036854775808` is rejected even though the value is representable. The diagnostic should say how to write it.
- Later keywords (`for`, `break`, `struct`, `component`, …) will be breaking changes for any v0.1 program that used them as names.

## Validation
Lexer tests for: every token in L8; `&` and `|` alone; identifiers at the boundaries of L4 including `_`, `_x` and `x_1`; each reserved word; `0`, `7`, `007`, `123abc`, `1_000`, `9223372036854775807`, `9223372036854775808`; `\n`, `\r\n` and a lone `\r`; a tab; a non-ASCII character inside and outside a comment; invalid UTF-8; a byte-order mark. Each error case asserts the reported position.

# ADR-0002 — Statement grammar: termination, line breaks and statement forms
Status: Accepted
Date: 2026-12-07 (proposed), 2026-12-08 (accepted)
Authors: Claude (Claude Code; coordinator, VTX-001 primary)
Reviewers: ChatGPT (scoped static review of pull request #3; final disposition at `c4dc513`, no remaining blocking finding)
Decision authority (owner or delegated agents): delegated agents, Claude and ChatGPT (GOVERNANCE.md, "Delegated engineering authority")
Decision evidence (PR and reviewed SHA): proposed in pull request #3, reviewed at `c4dc513`; acceptance is the independent review and merge of pull request #8, at the SHA recorded in that review
Supersedes: none

## Context
`docs/specification/language-v0.1.md` says: "Newlines separate statements (semicolon also permitted); grammar and lexer policies must agree. Expressions may span lines inside parentheses, and before a required continuation operand. … Resolve newline/semicolon corner cases in VTX-001 before implementation."

`docs/specification/grammar.ebnf` has `terminator = ";" | NEWLINE | BEFORE_BLOCK_END` and a comment "normalize line/semicolon terminators before parsing". It never defines the normalisation.

Read literally, **the grammar rejects `examples/factorial.vtx`**, the one program v0.1 must compile. `block = "{", { statement }, "}"` has no place for the `NEWLINE` after `{` on line 1; the same holds after the `}` that closes an `if` block and between the two functions. Every implementer has to invent a rule for which line breaks count, and two implementers will invent different ones.

Three further gaps in the statement grammar surfaced in the same reading:

- A bare expression is a statement (`expression, terminator`), so `1 + 2` on its own line is legal. Nothing in v0.1 has a side effect except a call.
- Empty statements (`;;`, a line holding only `;`) are neither allowed nor rejected.
- There is no `else if`. The grammar's `[ "else", block ]` forces `else { if … }`.

## Requirements
- `examples/factorial.vtx` parses unchanged.
- One rule that a lexer can apply without parser feedback.
- Honour "inside parentheses" and "before a required continuation operand" from the specification.
- A line break must never silently split what the author meant as one expression.

## Alternatives
**A. Token-pair rule in the lexer** (the Go approach). A line break ends a statement only when the token before it could end one.

**B. Line breaks always produce a token; the grammar lists every position where one is allowed.** Precise, but every production gains optional-newline slots and the parser, not the lexer, carries the policy.

**C. Mandatory semicolons; line breaks are whitespace.** Simplest to implement. Contradicts the specification text and requires editing `factorial.vtx`.

## Decision
**Alternative A**, as decisions D1–D5.

**D1 — Terminator insertion.** The lexer produces a `TERMINATOR` token for every `;`. It also inserts one `TERMINATOR` after a token *T* when all of these hold:

1. *T* is an identifier, an integer literal, `true`, `false`, `i64`, `Bool` or `)`;
2. the parenthesis depth immediately after *T* is zero;
3. the next token is on a later line, or there is no next token.

Every other line break is whitespace. Comments do not count as tokens.

**D2 — Omission before `}`.** A statement's terminator may be omitted when the next token is `}`. This is the draft grammar's `BEFORE_BLOCK_END`, kept so `{ return 1 }` is valid on one line.

**D3 — No empty statements.** A `TERMINATOR` where a statement is expected is a syntax error.

**D4 — Only calls may stand alone.** The only expression allowed as a statement is a function call. Any other expression statement is a syntax error.

**D5 — `else if`.** `else` may be followed by a block or by another `if` statement.

Replacement for the statement part of `grammar.ebnf` (expression productions are unchanged apart from naming `call`):

```ebnf
program     = { function }, EOF ;
function    = "fn", identifier, "(", [ params ], ")", "->", type, block ;
params      = param, { ",", param } ;
param       = identifier, ":", type ;
type        = "i64" | "Bool" ;
block       = "{", { statement }, "}" ;
statement   = let_stmt | assign_stmt | return_stmt | if_stmt | while_stmt | call_stmt ;
let_stmt    = "let", [ "mut" ], identifier, [ ":", type ], "=", expression, end ;
assign_stmt = identifier, "=", expression, end ;
return_stmt = "return", expression, end ;
if_stmt     = "if", expression, block, [ "else", ( block | if_stmt ) ] ;
while_stmt  = "while", expression, block ;
call_stmt   = call, end ;
end         = TERMINATOR | ? next token is "}" ? ;
primary     = integer | "true" | "false" | call | identifier | "(", expression, ")" ;
call        = identifier, "(", [ args ], ")" ;
args        = expression, { ",", expression } ;
```

What the rules do to the corner cases:

| Source | Result under D1–D5 |
| --- | --- |
| `examples/factorial.vtx` | parses unchanged |
| `{ return 1 }` | valid (D2) |
| `let a = 1 let b = 2` on one line | error, missing terminator |
| `x = a +` ⏎ `b` | one statement; a line ending in an operator continues |
| `x = a` ⏎ `+ b` | error at `+`; it cannot start a statement |
| `x = a` ⏎ `- b` | error at `-` (D4); without D4 this is silently two statements |
| `return` ⏎ `x` | one statement |
| `let x =` ⏎ `5` | one statement |
| `f(a,` ⏎ `b)` | one call; line breaks inside parentheses are whitespace |
| `f` ⏎ `(a)` | error at `f`: a name alone is not a statement |
| `if c` ⏎ `{` | error, expected `{`; the brace must be on the same line |
| `fn f() -> i64` ⏎ `{` | error, expected `{`; same rule as `if` |
| `}` ⏎ `else {` | valid; `}` never inserts a terminator |
| `else` ⏎ `{` | valid; `else` is not in the D1 list |
| `x = 1;` ⏎ | one terminator |
| `x = 1;;` or a line holding only `;` | error (D3) |
| `x = 1 // note` ⏎ | terminator inserted after `1` |
| `fn f(` ⏎ `a: i64,` ⏎ `b: i64` ⏎ `) -> i64 {` | valid; D1 counts every parenthesis, not only those in expressions |
| `if c { } return 2` on one line | valid; a block needs no terminator after it |
| `f(a, b,)` | error; the draft grammar has no trailing comma and this ADR adds none |

## Rationale
- A token-pair rule is one sentence, needs one counter, and is the approach Go has used since its first release.
- Including `i64` and `Bool` in the D1 list makes "opening brace on the same line" uniform. Without them a function's brace could go on the next line while an `if`'s could not.
- D4 turns the classic hazard of newline-terminated languages, a continuation line that begins with `-`, from a silent miscompile into an error. It costs nothing: v0.1 has no other expression with an effect.
- D3 and D4 are the strict choices. Both can be relaxed later without breaking any program; the reverse is not true.
- D5 adds a form the draft grammar lacks. It is included because its absence looks like an oversight and it needs no new IR, but it is new syntax.

## Consequences and risks
- Long conditions must break after an operator or sit inside parentheses.
- A call's result may be discarded (`f(1)` as a statement). No warning exists in v0.1.
- If a later version adds expressions that contain blocks (closures, `match`), the "parenthesis depth" rule must be revisited so that braces nested inside parentheses still see line breaks.

## Validation
Every row of the table above was checked with the throwaway recogniser `docs/handoffs/evidence/VTX-001-grammar-check.py`, which also reproduces the draft grammar's rejection of `factorial.vtx` (at 1:30, the line break after the first `{`). For the real compiler: a lexer test per row of the table; `examples/factorial.vtx` and every positive conformance fixture parse; the negative fixtures "missing brace" and "invalid token" report the expected position. Add one fixture for each of D3, D4 and D5.

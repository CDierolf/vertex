# Engineering handoff

Task ID: VTX-051
Primary: Claude (session VERTEX-DX-01)
Reviewer: none yet
Branch: `docs/VTX-051-first-hour`
Base SHA: `5d0b809404036f17f02027c7f182733c9cb7a455`
Head SHA: the coordinator is told it; a file cannot name the commit that holds it
Status: in progress. The message table below is complete, and VTX-052 starts from it.

## Compiler messages: what they say today, and a proposal

Input for VTX-052. Nothing in the compiler changes under VTX-051.

Each message under "today" was printed by the official command built from the base SHA. Each one under "proposed" is a draft that no compiler prints. Kind and position stay as they are. Section 6.2 makes the wording of a message and of further lines free, and its escapes still apply to both.

A proposal has to be true for every program that reaches the same place in the compiler, not only for the one that prompted it. So each place has programs that reach it for another reason; they are marked "also". `T` stands for the token found, as the compiler names it today.

### 1. A type is expected

`type_expression` in `compiler/parser/statements.rs`. Kind `syntax`, at the token found.

| Program text | Position | Today |
| --- | --- | --- |
| `fn yes() -> bool {` | 1:13 | ``expected a type, found `bool` `` |
| `let n: int = 1` | at `int` | ``expected a type, found `int` `` |
| also `fn main() -> {` | 1:14 | ``expected a type, found `{` `` |
| also `fn f(n: 1) -> i64 {` | 1:9 | ``expected a type, found `1` `` |

Proposed for all: ``expected a type, `i64` or `Bool`, found T``

### 2. A character that begins no token

`describe_invalid` in `compiler/lexer/scanner.rs`. Kind `invalid-token`, at the character. Today every one of these is ``unexpected character `C` ``, where `C` is the character.

| Character | Program text | Proposed |
| --- | --- | --- |
| `"` | `println("Hello")`, `let name = "vertex"` | ``unexpected character `"`: v0.1 has no strings, and a program cannot print`` |
| `'` | `let c = 'a'` | ``unexpected character `'`: v0.1 has no characters or strings`` |
| `#` | `# a comment` | ``unexpected character `#`: a comment begins with `//` `` |
| `.` | `1..10`, `0.5`, also `x.y` | ``unexpected character `.`: v0.1 has whole numbers only, and no ranges or fields`` |
| `[` and `]` | `[1, 2]` | ``unexpected character `[`: v0.1 has no arrays`` |

Every other character keeps today's message. A string gives two errors, one for each quotation mark; making that one error changes what the lexer reports, not its wording, and is not proposed here.

### 3. An unknown name that is `print` or `println`

`resolve` in `compiler/semantic/mod.rs`. Kind `unknown-name`, at the name. The place is reached for a callee, a value and the target of an assignment.

| Program text | Today | Proposed |
| --- | --- | --- |
| `print(1)`, also `return print` | `unknown name print` | ``unknown name `print`: a v0.1 program cannot print`` |
| also `return reslt` | `unknown name reslt` | ``unknown name `reslt` `` |

The backticks follow the parser, which puts every name in them; the checker does not.

### 4. A statement that begins with a name and is neither an assignment nor a call

`identifier_statement` in `compiler/parser/statements.rs`. Kind `syntax`, at the name (section 3.1 fixes that). Today the message is always:

``expected `=` or `(` after `X`: only an assignment or a call may start with a name``

`X` is the name and `Y` the token after it. The proposal looks at both. The first row that fits decides:

| Row | When | Program text | Proposed |
| --- | --- | --- | --- |
| a | `Y` is one of `+ - * / %`, and the next token is a `=` that touches it | `i += 1`, also `loop += 1` with a variable `loop` | ``v0.1 has no `+=`: write `i = i + ...` `` |
| b | `Y` is `+` or `-`, and the next token is the same and touches it | `i++` | ``v0.1 has no `++`: write `i = i + 1` `` |
| c | `Y` is `:` | `a := 0`, `a: i64 = 0` | ``expected `=` or `(` after `a`, found `:`: a variable is declared with `let` `` |
| d | `X` is `for` or `loop` | `for i in 10 {`, `loop {` | ``v0.1 has no `for` statement: a loop is written with `while` `` |
| e | `X` is `break` | `break` | ``v0.1 has no `break` statement: a loop ends when its condition is false, or at a `return` `` |
| f | `X` is `continue` | `continue` | ``v0.1 has no `continue` statement: put the rest of the loop's body in an `if` `` |
| g | `X` is `elif` | `} elif false {` | ``v0.1 has no `elif` clause: write `else if` `` |
| h | `X` is `var` | `var x = 1` | ``v0.1 has no `var` statement: a variable is declared with `let`, or with `let mut` if it changes`` |
| i | `Y` is the end of the line, `;`, `}` or the end of the file | `a` as a last line, also `print` with `(1)` on the next line | ``expected `=` or `(` after `a`, found end of line: a function gives its value back with `return` `` |
| j | otherwise | also `x y`, `x == 1`, `a, b = 0, 1`, `a + 1`, `i - -1` | ``expected `=` or `(` after `x`, found `y`: a statement that begins with a name is an assignment or a call`` |

Why the order and the conditions are as they are:

- None of the words in rows d to h is reserved (section 2.3), so each can be the name of a variable. Rows a to c come first because `loop += 1` is about `+=`, whatever `loop` is. With a variable named `for`, the statement `for + 1` still reaches row d. Its message is true then too, since v0.1 has no `for` statement, but it is not the most useful one.
- "Touches" keeps `i - -1`, two operators of v0.1 with a space between them, out of row b.
- Row i comes after d to h, so that `break` alone on a line gets its own message.

### 5. Something other than a function at the top of the file

`function` in `compiler/parser/statements.rs`, its `fn`. Kind `syntax`, at the token found.

| Program text | Today |
| --- | --- |
| `const LIMIT: i64 = 10` | ``expected `fn`, found `const` `` |
| `func main() -> i64 {` | ``expected `fn`, found `func` `` |
| also a `}` too many at the end | ``expected `fn`, found `}` `` |

Proposed for all: ``expected `fn`, found T: a v0.1 file holds only functions``

### 6. `if` where a value is needed

`primary` in `compiler/parser/expressions.rs`, only when the token found is `if`. Kind `syntax`, at the `if`.

| Program text | Today | Proposed |
| --- | --- | --- |
| `let m = if true { 1 } else { 2 }` | ``expected an expression, found `if` `` | ``expected an expression, found `if`: `if` is a statement and has no value`` |
| also `return while` | ``expected an expression, found `while` `` | unchanged |

### 7. A function without a return type

`function` in `compiler/parser/statements.rs`, its `->`. Kind `syntax`, at the token found.

| Program text | Position | Today |
| --- | --- | --- |
| `fn main() {` | 1:11 | ``expected `->`, found `{` `` |
| `fn main() i64 {` | 1:11 | ``expected `->`, found `i64` `` |
| `fn main(): i64 {` | 1:10 | ``expected `->`, found `:` `` |
| also `-> i64 {` on the next line | 1:10 | ``expected `->`, found end of line`` |

Proposed for all: ``expected `->` and a return type, found T: every function returns an `i64` or a `Bool` ``

### 8. An assignment to something that is not a `let mut` variable

`statement` in `compiler/semantic/mod.rs`. Kind `immutable-assignment`, at the target. One message serves three cases today, and the checker already knows which it has.

| The target is | Program text | Today | Proposed |
| --- | --- | --- | --- |
| a plain `let` variable | `total = 1` | `cannot assign to total` | ``cannot assign to `total`: only a variable declared with `let mut` can change`` |
| a parameter | `n = n + 1` | `cannot assign to n` | ``cannot assign to `n`: it is a parameter; copy it into a `let mut` variable`` |
| a function | `main = 1` | `cannot assign to main` | ``cannot assign to `main`: it is a function`` |

### 9. The source line, with a mark under the position

Today a diagnostic is its header line and nothing else. Proposed: two further lines after the header, the source line and a mark:

```text
sum.vtx:6:9: error[immutable-assignment]: cannot assign to `total`: only a variable declared with `let mut` can change
    total = total + i
    ^
```

What it has to respect:

- **The header stays as it is**, first and on one line. Editors and the conformance runner read it.
- **Escapes.** Rule 2 of section 6.2 applies to the further lines, and a tab is in its table. Leaving out the white space at the start of the line keeps the usual tab out of sight. A tab elsewhere is written `\u{9}`, and the mark has to count what is written, not the bytes of the source.
- **A limit.** A source line may be 16 MiB long, and up to 100 headers are written (ADR-0010, C6). Proposed: at most 80 characters of the line as written, around the position, with `...` at an end that was cut, and never a cut inside an escape.
- **No excerpt** where there is nothing to point at: `source-too-large`, invalid UTF-8, `missing-main` and an empty line, such as the end of a file that ends with a line break.
- **A mark that can be off.** A character that a terminal draws two columns wide, before the position on the same line, moves the mark. The header's column stays right.

### What the change touches besides the messages

`compiler/parser/tests/errors.rs` pins three of today's messages: for `let` at the top of a file (place 5), for `fn f() -> x` (place 1) and for `x + 1` as a statement (place 4). I found no other test in `compiler/`, `tools/` or `tests/` that pins one of the messages above; I read for it and did not change a message to see.

Place 9 adds lines to standard error. `tools/cli/tests/many.rs` and `tools/cli/tests/streams.rs` test what is written for many and for long diagnostics, so look at both before starting it; I have not worked out which of their assertions it changes.

### Left out on purpose

- **More than one syntax error in a run.** The parser stops at the first (`compiler/parser/mod.rs`). Going on needs recovery in the parser, a larger change than wording.
- **`vertex --version`.** ADR-0010, C2, decided it: a usage error until there is an accepted ADR on versioning.
- **`n // 2` for an integer division.** It is a comment by section 2.2, and v0.1 has no warnings (section 4.5). The guide says so.

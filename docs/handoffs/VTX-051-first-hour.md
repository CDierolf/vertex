# Engineering handoff

Task ID: VTX-051
Primary: Claude (session VERTEX-DX-01)
Reviewer: a Claude reviewer agent that wrote none of it, a same-vendor agent review: of `84ca35c`, changes requested; of `9c7a4ed` and of `1992c0b`, approved with suggestions. When this line was written, ChatGPT's formal review of #139 was still to come
Branch: `docs/VTX-051-first-hour`
Base SHA: `5d0b809404036f17f02027c7f182733c9cb7a455`
Head SHA: the coordinator is told it; a file cannot name the commit that holds it
Status: two changes. The first is `README.md`, this handoff and the board entry, on the branch above. The second is the guide to the language, on `docs/VTX-051-guide`, and the last section is about it; the sections before that describe the first.

## Scope and acceptance criteria

The board's entry for VTX-051 is the contract. This change covers its first part. ChatGPT asked through the vendors' inbox for the README to come first, as the coordinator reports it; its six points and the coordinator's two are what the README was written to:

1. what there is today, told apart from what is planned, at the top;
2. the status, with the conformance numbers, a CI run and the handoff;
3. that programs are written as machine code without LLVM, an assembler or a linker, and that the compiler itself is built with Rust and its linker;
4. the later aims, each marked as proposed, accepted or planned, with its record;
5. steps that were run on the commit, in the order in which somebody types them, with `Bool`, the exit status and "cannot print";
6. how the work is done, in a few lines, and no review called independent;
7. what changes weekly in one table, and a short list of what v0.1 still misses;
8. every link checked.

## The first hour

What was done, in this order, before the specification or the compiler was opened: a clone as the README says, at the base SHA; its build steps; its example; then ten programs, with what was expected written down before the first compile. After that the programs were corrected from the messages alone, and small probes added. The Rust toolchain was already installed, so that step was not tried.

| Program, as first written | Expected | Got |
| --- | --- | --- |
| Hello world, as in Rust | a word on how to print | `"` is an unexpected character, twice |
| Sum of 1 to 10 with `for` and `+=` | one message for each thing that is missing | `.` is an unexpected character, twice |
| Fibonacci, as in Go | "functions are declared with `fn`" | ``expected `fn`, found `func` `` |
| Is it prime, with `bool` and `+=` | nearly legal | ``expected a type, found `bool` `` |
| Greatest common divisor with a tail expression | 12, or "write `return`" | the message of place 4 |
| Maximum with `if` as a value, and `i32` | 7, or "the only integer type is `i64`" | ``expected a type, found `i32` `` |
| Collatz steps, as in Python | "a comment begins with `//`" | `#` is an unexpected character |
| A number as a condition, a fraction, a string | four messages at once | the characters only; the types after they were gone |
| Misspelt name, missing argument and `return`, a name twice | all at once | all six at once |
| 300 as a result, and a division by zero | status 44 | status 44 |

One of the ten compiled as first written, the last. What got in the way, ranked:

1. The type `Bool` cannot be guessed, and neither the README nor the message names it.
2. Nothing says that a program cannot print, and that the exit status is its only result.
3. One message covers `for`, `loop`, `break`, `continue`, `var`, `elif`, `+=`, `++`, `:=` and a tail expression.
4. Deep recursion ends in a segmentation fault without a word from Vertex. Section 5.4 leaves it undefined.
5. `n // 2` is `n` and a comment, without a message.
6. The README used `vertex` before it said how to build it, and did not say how the shell finds it.
7. ``expected `->`, found `{` `` does not say that every function returns a value.
8. `cannot assign to total` does not mention `let mut`.
9. Errors in the grammar come one in a run, and no message shows the source line.
10. There is no `vertex --version`.

This README answers 1, 2 and 6, and says in short what 3 and 8 are about. 1, 2, 3, 7, 8 and half of 9 are in the table below, for VTX-052. 4 and 5 are for the guide. 10 is decided (ADR-0010, C2).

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

## Specification and ADR references

`docs/specification/language-v0.1.md`, sections 2.2, 2.3, 3.1, 4.5, 5.4, 6.1 and 6.2; ADR-0010, C2 and C6. This change decides nothing about the language.

## Implementation and files changed

- `README.md`: rewritten. New: "A first look" with what to know before writing a program, "Try it", "Status", "What is meant to set Vertex apart" and "How the work is done". Gone: the list of design goals, whose content is in the aims; the paragraph after it, which said that security, production readiness and performance "will be established by evidence"; the paragraph on the native emitter of pull request #16, which called its review independent; and the links to `PROJECT.md` and `CODE_REVIEW.md`, which `AGENTS.md` names. Kept as they were: the paragraph on the release recipe, the commands for work on the compiler, the diagram and the roadmap table.
- `orchestration/tasks/board.json` and `orchestration/tasks/README.md`: the entry VTX-051 and its row.
- This handoff.

## Exact test commands and observed results

All on `760260031c5d235179dac4c0043a3607ffd8cb89`, which has main at `cc647c8` (#140) merged in. The commit after it changes this handoff only. Earlier heads, `0dbb9a4` and `d97e568`, were run the same way, with 440 of 440 fixtures and 16 of 16 apart, the numbers before #135.

- **The README's steps**, taken out of the file by a script and run in a fresh clone of that commit, in order, through `orchestration/capped`: status 0, and the last line printed is `120`. The clone came from this repository's working copy and not from GitHub, and `rustup toolchain install` was left out, since the toolchain was there.
- **`orchestration/checks.sh`**, with two build jobs and two test threads: 16 of 16 checks pass. They ran in two lanes side by side, from a copy of the script outside the repository that only chooses the checks by name; on `84ca35c` the script itself ran as it is, and passed.
- **Conformance**, in those checks: `491 of 491 fixtures ran, 491 passed, 0 failed, 0 skipped`, and apart from them `17 of 17`, on the official executable, SHA-256 `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`.
- **The CI run that the README links**, 53078474010, is on main at `02402ec` (#138). GitHub's public interface says that its step "Conformance" passed. Its log was not read, since that needs a login. The step fails unless every fixture passes and their numbers are those of `tests/conformance/counts.txt`, which are 491 and 17 at that commit. The run on `cc647c8` had not ended.
- **Links**: 49 different ones in `README.md`; the 12 to the web answered 200, and the files and headings of the others exist.
- **The messages** in the tables were printed by the official command built from the base SHA.

## Skipped tests and why

There is no new test: no code changes. A mutation check and a second computation are for code.

## Correctness/security review notes

The README tells a reader to run a script of this repository and to put a directory of the clone first in `PATH`, for that shell only.

## Known limitations and outstanding questions

- The README says what is open today: #130, #103 and the list of what v0.1 misses. Whoever closes one of them changes that line.
- The conformance numbers change with the fixtures: whoever adds one changes the status table too.
- The steps were tried on one machine, by an agent that knows other compilers.

## Review findings and resolution

Review R139, a same-vendor agent review of `84ca35c`: changes requested. All six findings are taken, in `d97e568` and in this file. The same agent read `9c7a4ed` and approved with two suggestions, R139-7 and R139-8.

Since then #137 is fixed (#138), so it is off the list, and the status table has the numbers after #135 and the release gate of #140. At ChatGPT's wish, as the coordinator reports it, two sentences keep the roles in `.claude/agents` apart from the sessions on the owner's machine.

| Finding | Resolution |
| --- | --- |
| R139-1 (P2, blocks): "Still missing before v0.1" left out what the records ask for, a licence condition among it | Fixed. The list has six items, and each record is linked. #137 is a condition by ChatGPT's review of #136, which asks for a clean rebuild "before an artifact can be published"; I read that review. The row above the list says "licence texts" |
| R139-2: the table of aims does not cover strings and the standard library | Fixed: "how far the larger aims are" |
| R139-3: "Self-hosting" had no record | Fixed: the roadmap is linked |
| R139-4: not every message names the file, the line and the column | Fixed: "wrong in the program" |
| R139-5: who reviews was told too shortly | Fixed, in GOVERNANCE.md's words: at the exact head, by the vendor that did not write it, or by the owner or a reviewer whom the owner brings in |
| R139-6: this file did not name everything that is gone, and the pull request's description gave the wrong SHA for the checks | Fixed here. The description is the coordinator's; the SHA is above |
| R139-7 (on `9c7a4ed`): the owner's decisions are more than the three named | Fixed in `7602600`: limitations and departures, the C library and its open security entries, licences and signing, the contribution policy, the release |
| R139-8 (on `9c7a4ed`): this file named no reviewer | Fixed, at the top |
| R139-9 (on `1992c0b`): the sentence on sessions was not true of the one that coordinates | Fixed with the guide, in the reviewer's words |
| R139-10 (on `1992c0b`): the repository's settings and the follow-ups of #138 were missing from the list | Fixed with the guide: both are on it |
| R139-11 (on `1992c0b`): the line on ChatGPT's review said more than there was | Fixed with the guide, at the top |

## Next ready tasks and blockers

VTX-052, the messages, can start from this handoff. The guide waits for this change, because both touch `README.md`. Nothing blocks.

## Owner approval if applicable

Nothing here is reserved to the owner.

## The second change: the guide

Branch `docs/VTX-051-guide`, which has the first change merged in. It is reviewed after the first has merged.

**Files.** `docs/guide/language-v0.1.md`, the guide; `docs/guide/check_examples.py`, which runs its examples, and `docs/guide/test_check_examples.py`, its tests; in `README.md`, two links and the corrections R139-9 and R139-10; this section.

**What the guide is.** It shows the language as it is in v0.1 to somebody who programs in another one: seven programs with their sessions, the operators, how to read an error, what happens at run time, a table for people who come from Rust, Go or Python, and what does not exist yet. It is not normative and says so, and under each heading that restates rules it links their sections. Entries 4 and 5 of the ranked list are answered there: deep recursion in the words of section 5.4, without a number of calls, and `n // 2`.

**What ran, and on which commit.** All on `1bf104325c04fab5b6acb4c9258fefe9bd7afc2b`, which has main at `cc647c8` and the README's change at `1992c0b` merged in, with the official command that its recipe built, SHA-256 `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`. The commit after it changes this handoff only.

- The guide's examples: `7 of 7 examples print what language-v0.1.md shows`.
- The script's tests: 9 tests, all pass.
- `orchestration/checks.sh`, in two lanes as above: 16 of 16 checks pass, conformance 491 of 491 and 17 of 17 apart.
- The links in `README.md` (52 different ones) and in the guide (22), headings included: all good.
- Not run again: the README's steps in a fresh clone. No line of them changed since they ran on `7602600`.

The guide and its script were run the same way on `2f4805c`, before that merge. The guide's examples and the script have not changed since.

**How the examples are checked.**

```text
orchestration/capped python3 -I docs/guide/check_examples.py VERTEX docs/guide/language-v0.1.md
```

`VERTEX` is the official command. The script takes each program and the session after it out of the page, runs the session in an empty directory and compares what it prints with the page, letter by letter. It is meant to run in CI (VTX-055), so it does not trust the page:

- **No shell runs.** A command has one of four forms: `vertex check NAME.vtx`, `vertex build NAME.vtx -o NAME`, `./NAME` and `echo $?`. A name has no `/` and no `.`, so it stays in the directory. The script reads the whole page first and refuses it, with status 2, before anything runs.
- **Only the file it was given runs as `vertex`**, whatever `PATH` says.
- **No fenced example drops out.** Any code fence but a `vertex` block and a `console` block is refused, also indented, quoted or with `~~~`. An example without a fence, such as one indented by four spaces or in `<pre>`, is not seen.

What remains trusted is the compiler: a program from the page is compiled and run, and a v0.1 program can only calculate.

The tests were written first. On the script before review R051, as it is at `9de6e5d`, 5 of the 9 tests of this change fail, among them one in which a page ran `touch`. Then twelve defects were planted in copies of the new script: eleven were noticed. The twelfth took out the test whether `VERTEX` may be executed, and makes no difference to the status: starting the file then fails, with status 2 as well.

**There is no second computation.** For the guide's seven sessions the script works out no answer of its own: it says whether what a program prints is, letter by letter, what the page shows. What the programs print comes from the compiler, which this change leaves as it is, and some of its tasks have second computations of their own, such as the one of all fixtures in the handoff of VTX-011.

Neither `orchestration/checks.sh` nor CI runs the script or its tests yet. That is VTX-055. Until then a message that changes makes the guide wrong without anybody noticing.

**What the guide says outside its seven programs** was run as well, with the official command:

(These ran on the official command with the SHA-256 above, before the commit.)

- one program that returns 100 only if all of these hold: the largest `i64` plus 1 is the smallest, `-7 / 2` is -3, `-7 % 2` is -1, `7 // 2` leaves 7, the `while` form of `for i in 0..10` ends at 10, an inner block may declare a name again, `;` may separate two statements on one line, and `&&` leaves out a division by zero on its right. It returned 100;
- a `main` that returns 300, 256 and -1: statuses 44, 0 and 255;
- each entry of the left column of the table for other languages, in a program of its own: the compiler refuses each;
- the smallest `i64` divided by -1: status 70 and the message that the guide gives;
- a recursion 100,000 calls deep: a segmentation fault and nothing from Vertex;
- what review R051 brought in: `factorial(20)` is positive and `factorial(21)` negative; `7 / 2` is 3; a parameter copied under its own name is refused and under another name works; `let _ = 1` and a `let` outside a function are refused; a chain of 127 `+` compiles and one of 128 does not; an error after a `return` is reported; 103 errors give 100 lines and `vertex: 3 more errors not shown`. Python's own results were printed by Python. What a debug build in Rust does is from my knowledge and was not run.

**Known limitation.** VTX-052 changes the message `cannot assign to total`, which the guide shows once. The task is ready and merges after v0.1. It changes line 3:5 of `broken.vtx` in the guide, and nothing else there, as its session reports.

**Review R051**, a same-vendor agent review of `9de6e5d`: approved with suggestions. All ten are taken, in `2f4805c` and in this section.

| Finding | Resolution |
| --- | --- |
| R051-1: a new line may begin with an operator inside parentheses | Corrected |
| R051-2: Python's `/` was compared where `//` was meant; two differences were missing | Corrected: `7 / 2` and wrapping are added |
| R051-3: a copy of a parameter needs another name; `_` and the words of the language are no names | Added |
| R051-4: nothing said that a file holds only functions, or named the limits | Added |
| R051-5: the script could test another `vertex` | It starts the given file itself |
| R051-6: an example could drop out unnoticed | Any other fence is refused |
| R051-7: the script ran whatever the page said | Four forms, and no shell |
| R051-8: no commit was named | Named above |
| R051-9: only section 5.4 was linked | Each heading that restates rules has its sections |
| R051-10: three sentences were a little off | Corrected |

**The second review**, a same-vendor agent review of `811ad666a046c78f061d7eabab01ff87e96f7310`: approved with suggestions. What is text is corrected here, by the coordinator. What is in the script or its tests is done in VTX-055, before CI runs them.

| Finding | Resolution |
| --- | --- |
| R051-11: a program that never ends, or was not built, passes if the page shows the script's own words for it | VTX-055 |
| R051-12: text of the page reaches the terminal or the log unescaped | VTX-055 |
| R051-13: an example without a fence is not seen | The sentence above is limited to fences; VTX-055 gives the script the number of examples to expect |
| R051-14: the tests leave open the rule that keeps a page in its directory, and three more | VTX-055 |
| R051-15: "Operators" linked too few sections | Sections 2.3 and 4.2 added |
| R051-16: the number of tests that failed before | Corrected to 5, counted again by the coordinator |
| R051-17: a program's output is read without a limit | VTX-055; no v0.1 program can print |
| R051-18: the README credited the reviews with a condition that the coordinator set | Corrected |

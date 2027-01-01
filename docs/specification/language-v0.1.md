# Vertex language v0.1 — bootstrap specification

Status: Accepted for the v0.1 bootstrap compiler.
Decision authority: the delegation in GOVERNANCE.md as it stood when each record was accepted: Claude and ChatGPT for ADR-0002 to ADR-0006, ADR-0008 and RFC-0005, the Claude coordinator for ADR-0009, ADR-0010, ADR-0012, ADR-0014 and ADR-0016. Each record names its own.
Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012, ADR-0014 and ADR-0016 in `docs/decisions/`, and RFC-0005 in `docs/rfcs/`.

This document and `grammar.ebnf` are normative.
Each rule names the decision it comes from, for example (D1) or (S5); the records hold the reasoning and the rejected alternatives.
Where this document and a record disagree, that is a defect to report, not a choice for the implementer.
This document deliberately excludes future web syntax.

## 1. Scope
A v0.1 program is one source file that contains function definitions.
The only types are `i64` and `Bool`.
There are no globals, closures, heap allocation, strings, arrays, floating point, external calls or implicit conversions.

## 2. Lexical structure

### 2.1 Source text
Source is UTF-8, and invalid UTF-8 is an error (L1).
Code points above U+007F may appear only inside comments; anywhere else they are an invalid token (L1).
A leading byte-order mark is therefore an error.

A source file contains at most 16,777,216 bytes, which is 16 MiB (Z1).
Every byte counts: a byte-order mark, comments, white space and line breaks.
A longer file is not a v0.1 program, whatever it contains (Z2); section 6.2 says how it is reported.
A later version may raise this limit and does not lower it (Z5).

### 2.2 Whitespace, line breaks and comments
Whitespace is space (U+0020) and horizontal tab (U+0009) (L2).
A line break is `\n` or `\r\n` (L2).
Line numbers count line breaks, starting at 1.
Outside a comment, a `\r` not followed by `\n` and every other control character are invalid tokens (L2).
A comment starts with `//` and runs up to, but not including, the next line break (L3).
Any code point may appear inside a comment.
There are no block comments.
A comment is not a token and does not affect terminator insertion.

### 2.3 Tokens
Tokens are formed by longest match (L8).
The punctuation and operator tokens are `( ) { } , : ; -> = == != < <= > >= + - * / % ! && ||` (L8).
A single `&` or `|` is an invalid token (L8).

The reserved words are `fn let mut if else while return true false i64 Bool` (L5).
No other word is reserved.

Letters are `A` to `Z` and `a` to `z`, and digits are `0` to `9`.
An identifier matches `[A-Za-z_][A-Za-z0-9_]*`, is case-sensitive and is not a reserved word (L4).
The single character `_` is reserved: it is not an identifier, and it is an invalid token wherever it appears (L4).

A maximal run of letters, digits and `_` that starts with a digit is one token.
It is an integer literal if it is `0`, or a nonzero decimal digit followed only by decimal digits (L6).
Any other such run is one invalid token: `007`, `123abc`, `1_000`, `0x10`.
A literal has no sign, separator, prefix or suffix.
A literal greater than `9223372036854775807` is an error whose span is the literal alone (L6).
`-9223372036854775808` is unary minus applied to an out-of-range literal and is rejected; the value is written `-9223372036854775807 - 1` (L7).

A character that begins no token is an invalid token one code point long.
So `café` is the identifier `caf` followed by an invalid token at `é`, and `1é` is the literal `1` followed by the same.

### 2.4 Statement terminators
The lexer produces a `TERMINATOR` token for every `;` (D1).
It also inserts a `TERMINATOR` after a token *T* when all of the following hold (D1):

1. *T* is an identifier, an integer literal, `true`, `false`, `i64`, `Bool` or `)`;
2. the parenthesis depth immediately after *T* is zero;
3. the next token is on a later line, or there is no next token.

Every other line break is whitespace.
Parenthesis depth starts at zero, rises by one at each `(` and falls by one at each `)`, but not below zero.
It counts every parenthesis in the file, not only those in expressions.
An inserted `TERMINATOR` has the position of the byte immediately after *T*.

Consequences, all of them checked in ADR-0002:

- A line that ends in an operator, `=`, `,` or `return` continues on the next line.
- A line break inside parentheses is whitespace.
- Outside parentheses, a continuation line cannot begin with an operator: `x = a` followed by `+ b` on the next line is an error at `+`.
- The opening brace of a function, `if` or `while` is on the same line as the token before it.
- `}` followed by `else` on the next line is valid, and so is `else` followed by `{` on the next line.

## 3. Syntax
`grammar.ebnf` gives the grammar over tokens.
Binary operators are left-associative.
Precedence, lowest first:

| Level | Operators |
| --- | --- |
| 1 | `\|\|` |
| 2 | `&&` |
| 3 | `==` `!=` |
| 4 | `<` `<=` `>` `>=` |
| 5 | `+` `-` |
| 6 | `*` `/` `%` |
| 7 | unary `-` `!` |

Statements:

- A `let`, assignment, `return` or call statement ends with a `TERMINATOR`, which may be omitted when the next token is `}` (D2).
- An `if` or `while` statement ends with its block and takes no terminator, so `if c { } return 2` is valid on one line.
- There are no empty statements: a `TERMINATOR` where a statement is expected is a syntax error (D3).
- The only expression that may stand as a statement is a call (D4).
- `else` is followed by a block or by another `if` statement (D5).
- `return` always has an expression, and every function has a return type.
- Parameter and argument lists have no trailing comma.

### 3.1 Position of a syntax error
A syntax error is reported at the token found where another was required, or at end of file if there is none (O4).
End of file has the position one past the last byte of the source; if the file ends with a line break, that is column 1 of the following line.

One case is fixed explicitly, because the general rule would point past the mistake.
A statement begins with `let`, `return`, `if`, `while` or an identifier, and an identifier that begins a statement must be followed by `=` or `(`.
If it is followed by anything else, the error is reported at the identifier.
So `f` with `(a)` on the next line is an error at `f`, and `x == 1` as a statement is an error at `x`.

Every other token where a statement or `}` is required is reported at that token under the general rule: `;` (D3), and the first token of an expression such as `1 + 2` or `- b` (D4).
After the closing `)` of a call statement the statement must end; `f(1) + 2` is an error at `+`.

### 3.2 Nesting limit
A program may nest to a depth of at most 128 (ADR-0008).

The body of a function has depth 1 (N1).
A block that is part of a statement is one level deeper than the block that holds the statement.
An expression that is part of a statement has the depth of the block that holds the statement.
The operand of a unary operator, each operand of a binary operator, the expression inside parentheses and each argument of a call are one level deeper than the expression or call statement they are part of.

Things side by side add no depth (N2): the statements of a block, the arguments of a call, and the clauses of an `else if` chain.
In `if a { } else if b { } else { }` the three blocks have the same depth, and so do the two conditions.

A source file in which a block or an expression is deeper than 128 is a syntax error (N3, N4).
A level is opened by a token: the `{` of a block, a unary operator, the `(` of a parenthesised expression, the `(` of an argument list unless the next token is `)` (Q1), and a binary operator, which opens the level of both its operands.
The error is reported at the first token in source order that opens a level deeper than 128: the first token read that takes the part of the program read so far beyond the limit.
A binary operator comes after its left operand and puts the whole of that operand one level deeper, so it is that token when the deepest part of its left operand was already at 128.

Binary operators are left-associative, so `a + b + c` has `a + b` one level below the second `+`.
A chain of 128 binary operators of one precedence level is therefore too deep, with the error at the 128th operator.
Parentheses can make a long chain shallower where it can be regrouped without changing its meaning.

## 4. Static semantics

### 4.1 Names and scopes
Functions and variables share one namespace (S1).
Every function is declared in the file scope and is visible in the whole file, before and after its definition.
Two functions with the same name are an error; there are no overloads.
A function name may be used only as the callee of a call, and a variable or parameter cannot be called (S1).

Each block opens a scope nested in the enclosing one (S2).
A function's parameters are declared in the scope of its body block, so a `let` directly in the body with a parameter's name is a duplicate declaration.
Two parameters with the same name are an error.
Two declarations of one name in the same scope are an error.
After a duplicate declaration the name still refers to the first declaration.
A name declared in a block may shadow a name from any enclosing scope, including a function name (S2).

A `let` binding is in scope from the end of its own statement to the end of its block (S3).
Its initialiser therefore sees the enclosing binding of the same name, if there is one.
A use before the declaration resolves to an enclosing binding, or is an unknown name.

### 4.2 Types
The types are `i64`, a signed 64-bit integer, and `Bool`, whose values are `true` and `false`.
The names are spelled `i64` and `Bool` in v0.1; whether to make the capitalisation uniform is an open question that must be settled before any release that promises compatibility (L9).
An integer literal has type `i64`; `true` and `false` have type `Bool` (S4).
There are no conversions and no implicit truthiness.

| Operators | Operands | Result |
| --- | --- | --- |
| `+ - * / %` | `i64`, `i64` | `i64` |
| unary `-` | `i64` | `i64` |
| `< <= > >=` | `i64`, `i64` | `Bool` |
| `== !=` | both `i64` or both `Bool` | `Bool` |
| `&& \|\|` | `Bool`, `Bool` | `Bool` |
| `!` | `Bool` | `Bool` |

`1 < 2 < 3` parses and is a type error by this table.

Further typing rules (S4):

- `let x = e` gives `x` the type of `e`. With an annotation, the type of `e` must equal the annotation.
- Every variable is initialised by its `let`; there is no declaration without a value.
- The target of an assignment must be a `let mut` variable in scope, and the value must have the variable's type. A plain `let` variable, a parameter and a function name are not assignable.
- The condition of an `if` or `while` has type `Bool`.
- A call supplies exactly the declared number of arguments, each with exactly the declared type. The call has the function's return type.
- The expression of a `return` has the function's return type.

A type mismatch is reported at the first byte of the expression that has the wrong type (O4).
An expression starts at the first byte of its first token, and a parenthesised expression starts at its `(`.
An expression in which an error was reported has no type, and causes no further diagnostic in the constructs that contain it.
So `return !5` in a function that returns `i64` has one error, at `5`.
Only what depends on the missing type is left out.
An operand or an argument that has a type is checked against what its place requires, whatever is wrong beside it.
So `true + missing` has two errors, a type mismatch at `true` and an unknown name after it, and the mismatch is the first.
Nothing is required of the other operand of `==` or `!=` when one of them has no type, and the arguments of a call with the wrong number of arguments need not be checked against the parameters.
Which expression a mismatch points at:

| Construct | Expression reported |
| --- | --- |
| operator other than `==` `!=` | the leftmost operand whose type is wrong |
| `==` `!=` | the right operand |
| `if`, `while` | the condition |
| `let` with an annotation | the initialiser |
| assignment | the value |
| call | the leftmost argument whose type is wrong |
| `return` | the returned expression |

### 4.3 Definite return
A function body must definitely return (S5).
The rule is structural:

- `return e` definitely returns.
- `if c B1 else B2` definitely returns if both `B1` and `B2` do, where `B2` may itself be an `if` statement.
- A block definitely returns if any statement directly inside it does.
- Nothing else definitely returns: not an `if` without `else`, and not a `while`, whatever their conditions.

A body that does not definitely return is an error reported at the function's closing brace.
Conditions are never evaluated at compile time, so `while true { return 1 }` as a whole body is rejected.

Statements that follow a definitely-returning statement in the same block are accepted, are fully name- and type-checked, and generate no code (S6).
A dead statement that fails those checks is still an error.

### 4.4 Entry point
The file must contain a function `main` with no parameters and return type `i64` (S7).
Its absence, or a `main` with any other signature, is an error.
If several functions are named `main`, the signature rule applies to the first, and the others are duplicate declarations.
`main` is otherwise an ordinary function and may be called.

### 4.5 Nothing else is diagnosed
v0.1 has no warnings (S6).
Unused functions, parameters and variables are not reported (S8).

## 5. Dynamic semantics

### 5.1 Evaluation
- The operands of a binary operator are evaluated left to right, and so are the arguments of a call.
- `&&` and `||` short-circuit: the right operand is evaluated only when the left operand does not decide the result.
- `i64` arithmetic is two's complement. `+`, `-`, `*` and unary `-` wrap modulo 2^64.
- `/` truncates toward zero, and `%` has the sign of the dividend, so `a == (a / b) * b + a % b` whenever neither operation traps.
- `let` evaluates its initialiser and binds the name. An assignment evaluates its value and stores it.
- `if` evaluates its condition once. `while` evaluates its condition before each iteration, and its body may run zero times.
- A call evaluates its arguments, passes them by value and runs the callee in a new activation. Recursion is permitted. `return` ends the activation with the value of its expression.
- The result of a call statement is discarded.

The compiler never evaluates operands at compile time (T3).
`1 / 0` compiles and traps when executed, and `9223372036854775807 + 1` compiles and wraps.

### 5.2 Traps
| Expression | Result |
| --- | --- |
| `x / 0` | trap, division by zero |
| `x % 0` | trap, division by zero |
| `i64 minimum / -1` | trap, integer overflow in division |
| `i64 minimum % -1` | `0`, no trap |

A trap does three things and nothing else (T1, Y1):

1. blocks SIGPIPE and SIGXFSZ with one `rt_sigprocmask`, ignoring the result;
2. makes one `write` of the message line to file descriptor 2, ignoring the result, including a short write;
3. terminates the process with `exit_group(70)`.

The exit status is the guarantee and the message is best effort.
The status is 70 whether standard error is open, closed, or a pipe whose reader has gone; in the last two cases no message appears.
It is 70 as well under a limit on the size of the files a process may write (`RLIMIT_FSIZE`, which `ulimit -f` sets).
Where the limit applies to standard error, it caps how much of the message can be written: at most the part before the limit, and nothing when the write would start at or past it (Y1).
The guarantee holds once the `write` returns: the write is blocking, so a trap waits as long as any write to standard error would.
A signal that is not blocked when it arrives can still end the process, SIGPIPE and SIGXFSZ among them when they arrive before step 1, and the status is then not specified.
Such a signal can come from another process, from the terminal or from the kernel, for example SIGKILL from the out-of-memory killer, SIGXCPU at a limit on processor time, or a timer set before the program started; or the write can raise it because a process asked the system to signal the program when what it writes to changes, as `O_ASYNC` with `F_SETOWN` does.
The status is not specified either when a filter on system calls keeps one of the trap's calls from being executed, or ends or signals the process at one of them (Y1).

The messages are `vertex: trap: division by zero` and `vertex: trap: integer overflow in division`, each followed by a newline (T2).
They carry no source location in v0.1.

A trap is identified by the pair of status 70 and the message.
A program whose `main` returns 70 exits with the same status and writes nothing.

### 5.3 Program exit
The program's entry code is not `main`.
It calls `main` and passes the result to `exit_group` (T4).
The kernel keeps the low 8 bits, so the exit status is the result modulo 256; a result of `-1` gives 255.

### 5.4 Stack exhaustion
Stack exhaustion is not a trap in v0.1, and this specification does not define what happens when a program exhausts its stack (T5).
v0.1 requires no stack check in generated code, so the outcome is whatever the operating system does when the stack cannot grow.
On Linux with a finite stack limit that is usually a SIGSEGV that ends the process; this describes the usual case and guarantees nothing.
It is an implementation limit, and no conformance test depends on it.
The compiler performs no tail-call elimination, so unbounded recursion of any shape uses stack without bound.

## 6. Compiler interface

### 6.1 Commands
```text
vertex build <source> -o <output>
vertex check <source>
```

- In each form the words come in the order shown, and `-o` is the only option and appears only where it is shown: `-o` before the source, `-o` joined to its path as in `-oout`, `--output`, a second `-o` and an extra operand are not of either form (C1).
- `vertex --help` and `vertex -h`, each as the only argument, write a usage that shows the two forms to standard output and exit with status 0, or with status 2 if the usage cannot be written. Its wording is not normative. Neither creates a file. If standard output is closed when the compiler starts, the status is 0 or 2 (C2).
- An operand that begins with `-` is not a path, so a command line with one is of neither form, and `-` does not stand for standard input or standard output. A file whose name begins with `-` is named with a directory part, as in `./-x.vtx` (C3).
- Every command line that is neither of the two forms nor `vertex --help` or `vertex -h` is a usage error, with status 2 of section 6.3. On a usage error the compiler reads no source and creates no file, so `vertex build bad.vtx`, without `-o`, exits with status 2 whatever `bad.vtx` contains. What this section and section 6.3 say of `check` and `build`, O7 included, is said of command lines of the two forms (C4).
- `-o` is required for `build`; there is no default output name (O3).
- Both commands first run the four phases of section 6.2 on the source. Until those phases have passed, `build` creates no file and reports no error about the output path (O7).
- `check` stops there. It does not lower the program to IR, verify IR or generate code, and it never writes a file (O7).
- `build` goes on to lower the program, verify the IR, generate code and write the output.
- On success, `build` writes the executable to a temporary file in the destination directory and renames it over the output path. An existing file is replaced, except where this section says otherwise below (O1).
- The output file is created executable, subject to the process umask (O3).
- `build` does not replace the source. If, when it looks just before the rename, the output path names the file the source was read from, the same device and inode after symbolic links are followed, it exits with status 2 after the four phases, and the source is as it was. This includes a hard link or a symbolic link to the source (C8).
- `build` does not replace an existing output that, when it looks just before the rename, is neither a regular file nor a symbolic link, such as a directory, a FIFO, a socket or a device, or is a symbolic link that, followed, leads to one of those. It exits with status 2 after the four phases, and the output path names what it named before. A symbolic link that leads to a regular file, to nothing, or to a target that cannot be examined, for example because the links form a loop or a directory on the way may not be searched, is replaced unless another bullet of this section refuses it: the link itself, not the file it names (C9).
- `build` performs no operation on the output path other than looking at what it names and that rename. The output path therefore names either what it named before the build or the complete executable, however the compiler process ends (O2).
- When `build` fails and reports the failure itself, with status 1, 2 or 3 of section 6.3, it removes the temporary file if it created one. The removal is best effort: if it fails, or if a signal ends the process, a temporary file may remain (O2).

The guarantee about the output path rests on `rename` being atomic, which is why the temporary file is in the destination directory.
It does not cover a system crash or a power failure.
Looking and renaming are two steps, and nothing makes them one: if another process changes what the output path names between them, the rename acts on whatever is there then. So the checks above of what the output path names guard against a mistake on the command line, not against a process that can write the destination directory, which could replace or remove the output path itself.

For the same `<source>`, `check` and `build` write the same diagnostics, and one exits with status 1 exactly when the other does (O7).
A `check` that exits 0 says that the source is a valid v0.1 program and nothing more.
`build` on that source can still exit 2, because the output cannot be written or section 6.1 does not let it replace it, or 3, because of a compiler error after checking.

### 6.2 Diagnostics
Each diagnostic starts with one header line on standard error (O4, O8):

```text
<path>:<line>:<column>: error[<kind>]: <message>
```

`<path>` is the source path as given on the command line, with the escapes described below.
`<line>` and `<column>` are 1-based and locate the first byte of the diagnostic's span.
`<column>` counts bytes from the start of the line.
`<kind>` is one of the identifiers below.
`<message>` is free text, and so are any lines after the header.
Their wording is not normative; the way they are escaped is.

#### Escapes in a diagnostic
A source path and a source file are untrusted text, and a diagnostic is read on a terminal.
On Linux, the only target of this version, a path is a sequence of bytes and need not be UTF-8.
The compiler writes `<path>` from the bytes of the path by three rules (O4):

1. A byte that is not part of a well-formed UTF-8 sequence is written `\x{hh}`, where `hh` is the byte as two lowercase hexadecimal digits.
   Each such byte is written on its own: the cut-off sequence `E2 82` is written `\x{e2}\x{82}`.
2. Each of the characters in the table below is written `\u{h}`, where `h` is its code point in lowercase hexadecimal without leading zeros.
3. Every other character is written unchanged, spaces and characters outside ASCII included.

| Characters | Why |
| --- | --- |
| U+005C | the backslash, so that a backslash in the written path always begins an escape |
| U+0000 to U+001F, U+007F to U+009F | control characters: line breaks and terminal escape sequences |
| U+2028, U+2029 | line and paragraph separators |
| U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+206F | bidirectional marks, embeddings, overrides and isolates, which reorder displayed text, and the deprecated formatting characters that change mirroring and shaping |
| U+200B to U+200D, U+2060 to U+2064, U+FEFF | zero-width and invisible characters |

The written form determines the path: reading every `\x{hh}` as that byte and every `\u{h}` as that character gives back the bytes of the path, and no two paths are written alike.
That is a property of the path on its own. A header as a whole is text for a reader and not a format to parse: a path or a message may itself contain `: `.
A file whose name contains the six characters `\u{1b}` is written `\u{5c}u{1b}`; a file whose name contains the escape character U+001B is written `\u{1b}`.

Rule 2 also applies to the text of `<message>` and of every further line of a diagnostic, with one difference: a backslash is written unchanged there.
That text is not read back, so a message that quotes a backslash from the source shows it as it was typed.
The line feed that ends a line of a diagnostic is not part of the text of that line.
A header is therefore always exactly one line.
A path that is well-formed UTF-8 and contains no character of the table is written as given.

The table does not try to make different paths look different, which no list can do: letters of different scripts look alike, and Unicode has more invisible characters than these.
It keeps a diagnostic on the lines the compiler meant, keeps terminal control sequences and the characters that explicitly direct reordering out of it, and lets the written path be read back.
Text in a right-to-left script is still laid out by the terminal's own bidirectional rules.

The compiler's other lines are escaped the same way (C5). `check`, `build` and a usage error write nothing to standard output, and `check` and `build` write nothing to standard error when they exit with status 0 (Q2). Every line the compiler writes to standard error that is not part of a diagnostic, such as one that reports a usage error, a source that cannot be read, an output that cannot be written or an internal error, has wording that is not normative, and is escaped: a path or other command-line argument that it quotes by the three rules for `<path>`, and the rest of its text by the rule for `<message>`, so that each is one line.

| Kind | Reported for | Position |
| --- | --- | --- |
| `source-too-large` | a source file longer than the limit of section 2.1 (Z3) | 1:1 |
| `invalid-token` | invalid UTF-8; outside a comment, a code point above U+007F, a `\r` without `\n` or another control character; `&`, `\|` or `_` alone; a malformed number such as `007` or `123abc`; any other character that begins no token | first byte of the token; for invalid UTF-8, the first byte after the longest prefix of the source that is valid UTF-8 |
| `integer-out-of-range` | a literal greater than `9223372036854775807` | first byte of the literal |
| `syntax` | every other violation of the grammar; nesting deeper than the limit of section 3.2 | section 3.1; for the nesting limit, section 3.2 |
| `unknown-name` | a name that is not in scope, as a value, a callee or an assignment target | the identifier |
| `not-a-function` | a call whose callee names a variable or parameter | the callee |
| `not-a-value` | a function name used in an expression other than as a callee | the identifier |
| `wrong-arity` | a call with the wrong number of arguments | the callee |
| `duplicate-declaration` | a second function, parameter or `let` of a name in one scope | the name in the second declaration |
| `immutable-assignment` | an assignment whose target is in scope but is not a `let mut` variable: a plain `let` variable, a parameter or a function name | the target |
| `type-mismatch` | section 4.2 | section 4.2 |
| `missing-return` | a body that does not definitely return | the function's closing brace |
| `main-signature` | a `main` with parameters or a return type other than `i64` | the name `main` in its declaration |
| `missing-main` | no function named `main` | 1:1 |

In the bytes `C3 28` that is the `C3`: the sequence it begins cannot be completed, and `28` is the character `(`. The same rule places a sequence cut off by the end of the file, an encoded surrogate and an overlong encoding at their first byte (C14).

The compiler must report the first error in source order within the first phase that fails; it may report more (O5).
The phases, in order, each over the whole file, except that decoding need not go beyond the limit of section 2.1:

1. decoding: a source file longer than the limit of section 2.1, and in a file within the limit, invalid UTF-8;
2. lexing: every other `invalid-token`, and `integer-out-of-range`;
3. parsing: `syntax`;
4. checking: every other kind.

So a stray `@` on the last line is reported before a syntax error on the first, and an absent `main` (1:1) is reported before any other checking error.
A file longer than the limit has that one error and no other (Z3).
The length of a source file is the number of bytes the source contains, not a size the file system reports, and the compiler decides on the first 16,777,217 bytes: it need not read or examine anything after them.
Each negative conformance fixture contains exactly one error, and tests assert only the path, position and kind of the first header line.

### 6.3 Compiler exit status
| Status | Meaning |
| --- | --- |
| 0 | success: the source passed the four phases and, for `build`, the output was written; or the command line was `vertex --help` or `vertex -h` and the usage was written |
| 1 | the source program was rejected |
| 2 | usage or I/O error: bad arguments or unreadable input, the usage of `--help` or `-h` when it cannot be written, and, for `build` only, an output that cannot be written or that section 6.1 does not let it replace |
| 3 | internal compiler error; for `build` this includes an IR verification failure, which `check` cannot report because it does not build IR |

The status does not depend on whether standard error can be written. When it is closed, or is a pipe whose reader has gone, the compiler exits with the status it would otherwise have exited with, and what it could not write is lost; a write that blocks makes the compiler wait, as any write would (C13). This is the rule of section 5.2 for a trap.
Where the compiler runs out of open files, at its limit on them (`RLIMIT_NOFILE`, which `ulimit -n` sets) or because the system's table of open files is full (`ENFILE`), the status can depend on whether standard error can be written, because a descriptor that is closed, or open only to name a file, when the compiler starts leaves room for another number of open files.
Where the compiler is run twice the same way, except that standard error can be written in one run and not in the other, and running out of open files in either of those ways keeps it from finishing its work in one of the two runs, or in both, what it does in each run is what sections 6.1 to 6.3 allow, C12 among them, and the two need not agree (V1).

If descriptor 0, 1 or 2 is closed when the compiler starts, or is open only to name a file (`O_PATH`), then when the compiler opens the source and when it looks at the output path, that descriptor is still as it was or has open on it one of these: the file that the name `/dev/null` leads to; a file opened there before any of the compiler's own code ran; a file opened there by code that the environment put into the compiler's process; or a file that the compiler's own code put there, which is not a regular file, cannot be opened for reading or for writing through a path that names the descriptor, and is such that every read and every write on it fails at once.
The compiler's own code is everything that runs in the compiler's process except the C library that the compiler's executable is linked with, its dynamic loader included, and except code that the environment put into the process, such as a library named by `LD_PRELOAD`; the start-up of the compiler's language runtime is the compiler's own code.
A source or output path that names such a descriptor, such as `/dev/stdin`, `/dev/fd/1`, `/proc/self/fd/2` or a symbolic link to one of them, therefore names nothing or the file then open on it, and what the compiler does follows from that by sections 6.1 to 6.3.
When descriptor 2 is such a descriptor and the source or output path names it, the status the compiler would otherwise have exited with (C13) is the one these sections give for what that path names under this paragraph (W2).

If the operating system refuses with an error an open of `/dev/null` that the compiler makes for such descriptors, then refuses it with an error, on one of them, the file of its own that the previous paragraph allows there, and the compiler does not go on with that descriptor as it was, then the compiler reads no source, runs none of the four phases (O7) and so reports no error (O5), creates no file, writes nothing to standard output, writes one line to standard error and nothing else, and exits with status 2; what it cannot write is lost (C13).
That status is in place of any other that sections 6.1 to 6.3 would give the command line: 0 for a usage that would be written (C2) or a source that would pass (O1 and O6's table), 1 for a source that would be rejected (O6's table and O7), one over the limit of section 2.1 included (Z2), 3 for an internal error (O6's table and Z4), and, when standard error is closed, the status C13 would keep (W2).

The compiler turns a Rust panic into status 3; left alone a panic exits 101 (O6).

No limit of code generation is a limit of the language (Z4).
`build` must not refuse a program that passed the four phases because its code, a frame or the executable is too large to encode: the limit of section 2.1 is there so that this cannot happen, and a compiler in which it does has a defect and exits with status 3.
The memory and the time a compiler needs, the threads and processes it starts, and how many files it has open are not specified, and neither is what happens when it cannot have them or exceeds a limit set on them, except that, if it cannot finish its work for want of them, it does not exit with status 0 or 1 (C12, V1). Any other failure to read the source or to write the output that the operating system reports to the compiler, such as a full disk or a quota, is status 2. When `vertex --help` or `vertex -h` cannot write the usage for want of the files it may have open, what it does is as C12 says, in place of C2's status 2 (V1).

## 7. Future features (non-normative)
Ownership/borrowing or alternative memory management; structured async concurrency; Result and Option; aggregates and generics; entity, component, state, render, server/client action, reactive and sql blocks.
Memory model and concurrency remain open decisions.

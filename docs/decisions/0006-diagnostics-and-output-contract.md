# ADR-0006 — Compile-time diagnostics and output-file contract
Status: Accepted
Date: 2026-12-07 (proposed), 2026-12-08 (accepted)
Authors: Claude (Claude Code; coordinator, VTX-001 primary)
Reviewers: ChatGPT (scoped static review of pull request #3; final disposition at `c4dc513`, no remaining blocking finding)
Decision authority (owner or delegated agents): delegated agents, Claude and ChatGPT (GOVERNANCE.md, "Delegated engineering authority")
Decision evidence (PR and reviewed SHA): proposed in pull request #3, reviewed at `c4dc513`; acceptance is the independent review and merge of pull request #8, at the SHA recorded in that review
Supersedes: none

## Context
The kit requires diagnostics and output-file behaviour that tests can assert, but does not define either:

- `language-v0.1.md`: "Reject unresolved identifiers, type mismatches, invalid assignment targets and wrong arity with spans. No artifact on failed compile; do not destroy previously existing output unless explicit overwrite is allowed."
- `tests/conformance/README.md`: "Verify diagnostic span, nonzero exit and no new output artifact."
- `docs/architecture/compiler.md`: "Compiler should exit nonzero on errors and print diagnostics to stderr." and "IR verification failures are compiler errors, not user-code diagnostics."

Gaps:

1. The overwrite sentence reads two ways. Either a *failed* build must leave an existing output alone and a successful build replaces it, or even a *successful* build needs an explicit flag before replacing a file.
2. No diagnostic format exists. The lexer and parser (proposed primary: Claude) and the type checker (proposed primary: ChatGPT) would each invent one, and "verify diagnostic span" could not be tested the same way for both.
3. "Nonzero" does not separate a source error from a usage error or a compiler bug.
4. Nothing says whether the compiler reports one error or several.

## Requirements
- Negative conformance tests are written once and pass regardless of which contributor wrote the phase that reports the error.
- A failed build never damages a previous good executable.

## Alternatives
- **Output:** (a) replace on success, leave untouched on failure; (b) refuse to replace an existing file without `--force`.
- **Format:** (a) one fixed header line per diagnostic; (b) JSON diagnostics; (c) leave the format to each phase.
- **Error count:** (a) first error only; (b) as many as possible; (c) first error required, more permitted.

## Decision
- **O1 — Success.** `vertex build` writes the executable to a temporary file in the destination directory and renames it over the output path. An existing file is replaced; no flag is needed.
- **O2 — Failure.** `build` performs no operation on the output path except the rename in O1. The output path therefore names either what it named before the build or the complete executable, however the compiler process ends. This rests on `rename` being atomic and does not cover a system crash or a power failure. When `build` fails and reports the failure itself, with status 1, 2 or 3, it removes the temporary file if it created one. That removal is best effort: if it fails, or if a signal ends the process, a temporary file may remain.
- **O3 — Output path.** `-o <path>` is required in v0.1; there is no default output name. The file is created executable, subject to the process umask.
- **O4 — Format.** Each diagnostic starts with one header line on standard error:

  ```text
  <path>:<line>:<column>: error[<kind>]: <message>
  ```

  `<path>` is the source path as given on the command line, escaped as described under "Amendment: escapes" below. `<line>` and `<column>` are 1-based and locate the first byte of the diagnostic's span. `<column>` counts bytes from the start of the line. `<kind>` is an identifier from O8. `<message>` and any lines after the header (source snippet, underline) are not normative.
  Position reported for each required error class:

  | Error | Position |
  | --- | --- |
  | invalid token, out-of-range literal | first byte of the token |
  | missing closing brace or other syntax error | the token found where another was required; end of file if none |
  | unknown name, not a function, wrong arity | the identifier (the callee, for arity) |
  | duplicate declaration | the name in the second declaration |
  | assignment to an immutable name | the assignment target |
  | type mismatch | first byte of the expression that has the wrong type |
  | missing return | the function's closing brace |
  | wrong `main` signature | the name `main` in its declaration |
  | absent `main` | 1:1 |
- **O5 — Error count.** The compiler must report the first error in source order within the first phase that fails. It may report more. Each negative conformance fixture contains exactly one error, and tests assert only the path, position and kind of the first header line.
- **O6 — Compiler exit status.** 0 success; 1 the source program was rejected; 2 usage or I/O error (bad arguments or unreadable input and, for `build` only, an output that cannot be written); 3 internal compiler error, which for `build` includes an IR verification failure. The CLI must turn a Rust panic into status 3 (panic hook or `catch_unwind`); left alone, a panic exits 101.
- **O7 — `vertex check`.** `check` runs the four phases of O5 (decoding, lexing, parsing, checking) and stops: it does not lower to IR, verify IR or generate code, and it never writes a file. `build` runs the same four phases first, and until they have passed it creates no file and reports no error about the output path. For the same source the two commands therefore write the same diagnostics, and one exits with status 1 exactly when the other does. What can go wrong after checking belongs to `build` alone: status 2 for an output that cannot be written, and status 3 for an IR verification failure or a later internal error. A `check` that exits 0 says that the source is a valid v0.1 program; it does not promise that `build` will succeed.

- **O8 — Kind identifiers.** The header carries a stable kind identifier so that tests do not depend on message wording. The identifiers, the conditions each one covers and the position each one reports are the table in `docs/specification/language-v0.1.md` section 6.2: `invalid-token`, `integer-out-of-range`, `syntax`, `unknown-name`, `not-a-function`, `not-a-value`, `wrong-arity`, `duplicate-declaration`, `immutable-assignment`, `type-mismatch`, `missing-return`, `main-signature`, `missing-main`. Adding, removing or renaming one is a specification change.

The first draft of this ADR left the identifier as an open question and deferred the list to VTX-004. It is fixed here instead, because the lexer and parser (VTX-004 and VTX-006, primary Claude) and the type checker (VTX-007, primary ChatGPT) must agree on the list before either writes a test. Points that O4 and O5 did not settle are settled in the specification alongside it: the position of an inserted terminator and of end of file (sections 2.4 and 3.1); the one syntax error that is reported at the start of the statement rather than at the unexpected token (section 3.1); which operand a type mismatch points at, and that an expression containing an error causes no further diagnostic (section 4.2); and the four phases O5 refers to, which are decoding, lexing, parsing and checking, each over the whole file (section 6.2).

O2 and O7 were narrowed after ChatGPT's review of pull request #8 at `359d0ab`. O2 had promised that no temporary file remains after a failure "for any reason", which a killed process or a failed removal cannot honour. O7 had promised `check` the same exit statuses as `build`, although `build` alone can fail on its output or in the back end.

### Amendment: escapes (2026-12-08)
O4 as accepted said that `<path>` is the path as given. A path is untrusted text: `a<ESC>[2J.vtx` would put a terminal escape sequence into every diagnostic, a line break in a path would forge a second header line, and a bidirectional override would show text in another order than it has. ChatGPT asked for escaping in its review of pull request #8, the lexer (VTX-004) implemented it, and its review of pull request #14 accepted that and asked for a precise contract that also tells a file name containing escape-like text from an escaped character. This amendment is that contract; the normative text is specification section 6.2, "Escapes in a diagnostic".

- A byte of the path that is not part of a well-formed UTF-8 sequence is written `\x{hh}`, two lowercase hexadecimal digits.
- The backslash, the control characters, the line and paragraph separators, the bidirectional and deprecated formatting characters and the zero-width and invisible characters, as listed in the specification, are written `\u{h}`: the code point in lowercase hexadecimal without leading zeros.
- Everything else is written unchanged.
- The same character rule applies to `<message>` and to any further line of a diagnostic, except that a backslash is kept there. O4 says that this text is not normative; that now means its wording. How it is escaped is part of the contract.
- "The bytes of the path" is meant for Linux, the only target of v0.1, where a path is a sequence of bytes. Another target needs its own sentence when it is added.

The backslash is escaped so that the mapping can be read back: a backslash in the output always begins an escape, so no two paths are written alike. Two alternatives were set aside. Leaving the backslash alone is what VTX-004 first did, and it makes `a\u{1b}` ambiguous. Writing a backslash as two backslashes also reads back, but adds a second escape form for no gain; with `\u{5c}` there is one form for characters and one for bytes.

A message is different: it is not normative and nobody reads it back, and the lexer quotes the offending character in it. A user who types a stray `\` should read ``unexpected character `\` ``, not `\u{5c}`. So a backslash in a message is kept, and only the characters that are unsafe on a terminal are escaped there.

The list is not an attempt to make different paths look different. No list can do that (letters of different scripts look alike), and Unicode has more invisible characters than the ones listed. Its purposes are the three above: one header line, no terminal control sequence and no character that explicitly directs reordering, and a written path that reads back. Two limits, recorded at the review of pull request #20: text in a right-to-left script is still laid out by the terminal's own bidirectional rules, and it is the path on its own that reads back, not the header as a whole, which is text for a reader (a path or a message may contain `: `). Diagnostics for programs to read would be a separate, structured output.

The list of characters is closed and written out, so that it does not change with the version of Unicode a compiler was built against. A later version of the specification may add to it.

## Rationale
- Replace-on-success is what every mainstream compiler does; the kit's "do not destroy previously existing output" is fully honoured by O2.
- Because source outside comments is ASCII and a comment runs to the end of its line, every token is preceded only by ASCII on its line, so byte columns equal character columns in v0.1.
- Requiring only the first error keeps error recovery out of the bootstrap parser without forbidding it.
- `check` stops after checking so that its answer depends on the source alone. An IR verification failure is a compiler defect, which the author of the program cannot act on. Stopping there also lets the negative conformance fixtures run as soon as the type checker exists (VTX-007), before IR and code generation.
- `build` validates the source before it looks at the output path so that a rejected program gives status 1 whatever `-o` names. Without that order, the same source could give status 1 under `check` and status 2 under `build`.

## Consequences and risks
- Rename-over is atomic only within one filesystem, which is why the temporary file lives in the destination directory.
- A compiler that is killed, or that cannot remove its temporary file, can leave that file in the destination directory. The output path itself is still either untouched or complete.
- A source can pass `check` and still fail `build` with status 2 or 3. Status 3 after a clean `check` is a compiler defect by definition.
- Tests match the kind identifier and the position, never the message text, so wording can change freely.
- Exit status 3 lets CI tell a compiler bug from a rejected program.

## Validation
For every negative fixture: status 1, expected `<path>:<line>:<column>: error[<kind>]:` at the start of the first header line, and the output path absent. One test pre-creates the output file, runs a failing build, and compares the file's bytes before and after. One test runs a successful build over an existing file and checks it was replaced. One test runs `build` on a rejected source with an output path inside a directory that does not exist, expects status 1, and expects `check` on the same source to write the same standard error with the same status. One test runs `build` on a valid source with that output path and expects status 2, with `check` exiting 0.

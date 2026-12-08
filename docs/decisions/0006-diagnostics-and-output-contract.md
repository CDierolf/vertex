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
- **O2 — Failure.** If the build fails for any reason, the output path is not created, modified or removed, and no temporary file remains.
- **O3 — Output path.** `-o <path>` is required in v0.1; there is no default output name. The file is created executable, subject to the process umask.
- **O4 — Format.** Each diagnostic starts with one header line on standard error:

  ```text
  <path>:<line>:<column>: error[<kind>]: <message>
  ```

  `<path>` is the source path as given on the command line. `<line>` and `<column>` are 1-based and locate the first byte of the diagnostic's span. `<column>` counts bytes from the start of the line. `<kind>` is an identifier from O8. `<message>` and any lines after the header (source snippet, underline) are not normative.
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
- **O6 — Compiler exit status.** 0 success; 1 the source program was rejected; 2 usage or I/O error (bad arguments, unreadable input, unwritable output); 3 internal compiler error, including an IR verification failure. The CLI must turn a Rust panic into status 3 (panic hook or `catch_unwind`); left alone, a panic exits 101.
- **O7 — `vertex check`.** Same diagnostics and exit statuses as `build`; never writes a file.

- **O8 — Kind identifiers.** The header carries a stable kind identifier so that tests do not depend on message wording. The identifiers, the conditions each one covers and the position each one reports are the table in `docs/specification/language-v0.1.md` section 6.2: `invalid-token`, `integer-out-of-range`, `syntax`, `unknown-name`, `not-a-function`, `not-a-value`, `wrong-arity`, `duplicate-declaration`, `immutable-assignment`, `type-mismatch`, `missing-return`, `main-signature`, `missing-main`. Adding, removing or renaming one is a specification change.

The first draft of this ADR left the identifier as an open question and deferred the list to VTX-004. It is fixed here instead, because the lexer and parser (VTX-004 and VTX-006, primary Claude) and the type checker (VTX-007, primary ChatGPT) must agree on the list before either writes a test. Points that O4 and O5 did not settle are settled in the specification alongside it: the position of an inserted terminator and of end of file (sections 2.4 and 3.1); the one syntax error that is reported at the start of the statement rather than at the unexpected token (section 3.1); which operand a type mismatch points at, and that an expression containing an error causes no further diagnostic (section 4.2); and the four phases O5 refers to, which are decoding, lexing, parsing and checking, each over the whole file (section 6.2).

## Rationale
- Replace-on-success is what every mainstream compiler does; the kit's "do not destroy previously existing output" is fully honoured by O2.
- Because source outside comments is ASCII and a comment runs to the end of its line, every token is preceded only by ASCII on its line, so byte columns equal character columns in v0.1.
- Requiring only the first error keeps error recovery out of the bootstrap parser without forbidding it.

## Consequences and risks
- Rename-over is atomic only within one filesystem, which is why the temporary file lives in the destination directory.
- Tests match the kind identifier and the position, never the message text, so wording can change freely.
- Exit status 3 lets CI tell a compiler bug from a rejected program.

## Validation
For every negative fixture: status 1, expected `<path>:<line>:<column>: error[<kind>]:` at the start of the first header line, and the output path absent. One test pre-creates the output file, runs a failing build, and compares the file's bytes before and after. One test runs a successful build over an existing file and checks it was replaced.

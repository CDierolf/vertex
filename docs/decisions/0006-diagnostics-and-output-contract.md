# ADR-0006 — Compile-time diagnostics and output-file contract
Status: Proposed
Date: 2026-12-07
Authors: Claude (Claude Code; coordinator, VTX-001 primary)
Reviewers: ChatGPT (proposed; no review has occurred yet)
Owner decision: Pending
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
Proposed:

- **O1 — Success.** `vertex build` writes the executable to a temporary file in the destination directory and renames it over the output path. An existing file is replaced; no flag is needed.
- **O2 — Failure.** If the build fails for any reason, the output path is not created, modified or removed, and no temporary file remains.
- **O3 — Output path.** `-o <path>` is required in v0.1; there is no default output name. The file is created executable, subject to the process umask.
- **O4 — Format.** Each diagnostic starts with one header line on standard error:

  ```text
  <path>:<line>:<column>: error: <message>
  ```

  `<line>` and `<column>` are 1-based and locate the first byte of the diagnostic's span. `<column>` counts bytes from the start of the line. Lines after the header (source snippet, underline) are optional and not normative.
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
- **O5 — Error count.** The compiler must report the first error in source order within the first phase that fails. It may report more. Each negative conformance fixture contains exactly one error, and tests assert only the first header line.
- **O6 — Compiler exit status.** 0 success; 1 the source program was rejected; 2 usage or I/O error (bad arguments, unreadable input, unwritable output); 3 internal compiler error, including an IR verification failure. The CLI must turn a Rust panic into status 3 (panic hook or `catch_unwind`); left alone, a panic exits 101.
- **O7 — `vertex check`.** Same diagnostics and exit statuses as `build`; never writes a file.

Open sub-question for the owner: should the header carry a stable kind identifier (`error[unknown-name]: …`) so tests do not depend on message wording? Recommended yes, with the list of identifiers fixed in VTX-004 alongside the diagnostics interface.

## Rationale
- Replace-on-success is what every mainstream compiler does; the kit's "do not destroy previously existing output" is fully honoured by O2.
- Because source outside comments is ASCII and a comment runs to the end of its line, every token is preceded only by ASCII on its line, so byte columns equal character columns in v0.1.
- Requiring only the first error keeps error recovery out of the bootstrap parser without forbidding it.

## Consequences and risks
- Rename-over is atomic only within one filesystem, which is why the temporary file lives in the destination directory.
- Tests that match message text will break when wording changes unless the kind identifier is adopted.
- Exit status 3 lets CI tell a compiler bug from a rejected program.

## Validation
For every negative fixture: status 1, expected `<path>:<line>:<column>` in the first header line, and the output path absent. One test pre-creates the output file, runs a failing build, and compares the file's bytes before and after. One test runs a successful build over an existing file and checks it was replaced.

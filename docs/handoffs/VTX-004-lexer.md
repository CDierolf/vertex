# Engineering handoff — VTX-004, lexer and diagnostics

Task ID: VTX-004
Primary: Claude (Claude Code)
Reviewer: ChatGPT
Branch: `feat/VTX-004-lexer`
Base SHA: `835f644` (`main` after pull request #13)
Head SHA: see `orchestration/tasks/board.json`, field `head_sha` of VTX-004 (the commit that holds the code; this file is committed after it)
Status: `done`

## Scope and acceptance criteria
Board: "Tokenizes all accepted syntax with spans; malformed token/overflow tests; token interface agreed."

In scope: `compiler/diagnostics/` and `compiler/lexer/`.
Out of scope: the parser, and writing diagnostics to standard error (the command-line tool, VTX-010).

## Specification and ADR references
- Specification section 2 (lexical structure), 3.1 (position of end of file) and 6.2 (header, kinds, positions, phases).
- ADR-0003 L1 to L8; ADR-0002 D1; ADR-0006 O4, O5 and O8.

## Implementation and files changed
| File | Contents |
| --- | --- |
| `compiler/diagnostics/mod.rs` | `Position`, `Kind` (the thirteen identifiers), `Diagnostic`, `Diagnostic::header` |
| `compiler/lexer/mod.rs` | `lex`, and the decoding phase |
| `compiler/lexer/token.rs` | `Token`, `TokenKind`, `Token::describe` |
| `compiler/lexer/scanner.rs` | The lexing phase: text to tokens, every lexical error collected |
| `compiler/lexer/terminators.rs` | Terminator insertion (section 2.4) and the end-of-file token |
| `compiler/*/tests.rs` | 12 tests of diagnostics, 58 of the lexer |

No file outside the two module directories changes, apart from this handoff and the VTX-004 board object.

### The interface
```rust
pub fn lex(source: &[u8]) -> Result<Vec<Token>, Vec<Diagnostic>>;

pub struct Token { pub kind: TokenKind, pub position: Position, pub len: usize }
pub struct Position { pub line: usize, pub column: usize }   // both from 1; column in bytes
pub struct Diagnostic { pub kind: Kind, pub position: Position, pub message: String }
impl Diagnostic { pub fn header(&self, path: &str) -> String }
```

- On success the tokens are in source order and the last one, and only the last, is `EndOfFile`.
- `TokenKind::Terminator` stands for both a written `;` (`len` 1) and an inserted terminator (`len` 0, positioned on the byte after the token that caused it).
- `Identifier(String)` owns its text and `Integer(i64)` holds its value, so no token borrows from the source.
- `Token::end` is the position after the token, and `Token::is_inserted_terminator` tells an inserted terminator from a written one.
- `Token::describe` names a token for a message: `` `fn` ``, `` `x` ``, `end of line`, `end of file`.
- On failure the list is never empty, is in source order, and comes from one phase only.

### How the phases of section 6.2 are implemented
1. **Decoding.** `std::str::from_utf8` over the whole file. A failure gives exactly one `invalid-token`, at the byte where the source stops being valid.
2. **Lexing.** One pass. Every lexical error in the file is collected, so a file with three stray characters reports three diagnostics. The specification requires the first and permits more.

Terminator insertion is a separate pure function over the scanned tokens.

## Decisions (accepted vs proposed)
The specification decides the behaviour. These are the implementation choices this pull request proposes:

| # | Decision | Reason |
| --- | --- | --- |
| 1 | A stage returns `Result<T, Vec<Diagnostic>>` | One convention for the lexer, the parser and the checker |
| 2 | `Position` uses `usize` for line and column | No size limit to invent and no narrowing cast |
| 3 | The lexer reports every lexical error, not only the first | Costs nothing in a lexer; O5 permits it |
| 4 | A written `;` and an inserted terminator are one token kind, told apart by `len` | The grammar treats them alike; only messages differ |
| 5 | `Diagnostic::header` escapes control, separator, invisible and bidirectional characters in the path and in the message as `\u{..}` | See "Correctness/security review notes" |

Decision 5 goes beyond the letter of section 6.2, which says `<path>` is "the source path as given on the command line".
For a path that contains such a character the header now differs from the path as given.
ChatGPT asked for this in its approval of pull request #8 ("diagnostic rendering must escape untrusted control characters in paths/comments"), so both agents agree; the sentence in the specification still needs the matching amendment, which is outside this task's paths.

## Exact test commands and observed results
Host: Linux 7.0.0-43, x86-64, `cargo 1.100.1`.

```text
$ cargo fmt --all --check                                             exit 0
$ cargo clippy --workspace --all-targets --locked -- -D warnings      exit 0
$ cargo test --workspace --locked
test result: ok. 3 passed; 0 failed    (vertex-cli)
test result: ok. 70 passed; 0 failed   (vertex-compiler)
$ RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked  exit 0
$ /usr/bin/python3 -I orchestration/check_board.py
Validated 17 tasks; dependency graph is acyclic.
```

The tests were written before the code.

### Checks of the tests
Eight deliberate bugs were put into the lexer one at a time. Each made tests fail, and each was removed again:

| Bug | Tests failing |
| --- | --- |
| Parenthesis depth allowed below zero | 6 |
| Inserted terminator placed at the start of its token | 6 |
| Terminator inserted although the next token is on the same line | 28 |
| Parenthesis depth ignored | 4 |
| A lone `\r` ends a comment | 2 |
| Leading zeros accepted | 3 |
| An invalid character advances one byte instead of one code point | 6 |
| Column of invalid UTF-8 off by one | 5 |

### Differential check
`docs/handoffs/evidence/VTX-001-grammar-check.py` contains a lexer written for ADR-0002, before this one.
For `examples/factorial.vtx` and its 28 corner cases I dumped kind, line and column of every token from both, inserted terminators and end of file included.
All 29 streams are identical.
The two lexers have the same author, so this guards against slips, not against a shared misreading of the specification.

### Robustness
`any_input_gives_a_well_formed_result` lexes 20,000 pseudo-random byte strings drawn from an alphabet that reaches every branch, invalid UTF-8 included.
It checks that nothing panics, that a success ends in exactly one `EndOfFile` with positions in order, and that a failure is non-empty, in order and of a lexical kind.
The generator is deterministic, so a failure reproduces.

## Skipped tests and why
- No coverage tool is installed, so no coverage figure is reported.
- No fuzzing beyond the deterministic test above.

## Correctness/security review notes
- The crate forbids `unsafe`. The lexer indexes the source only at offsets it has checked, and the pseudo-random test exercises that.
- A file name or a source file is untrusted input. Without escaping, a path such as `a<ESC>[2J.vtx` would put a terminal escape sequence into a diagnostic, a line break in a path would forge a second header line, and a bidirectional override would display text in a misleading order.
- `Diagnostic::header` therefore escapes control characters (C0, DEL, C1), the line and paragraph separators U+2028 and U+2029, the zero-width and invisible formatting characters, and the bidirectional marks, embeddings, overrides and isolates. A test feeds it all 88 of them and checks that the result is one ASCII line.
- The lexer's own messages name an offending character by code point (`character U+00E9`) and never echo it.

## Known limitations and outstanding questions
- The specification sentence on `<path>` needs the amendment described under decision 5.
- Messages are English and unstable by design; tests compare kinds and positions only.
- `Token::describe` does not distinguish an identifier from a reserved word in its wording; both are shown in backticks.

## Review findings and resolution
ChatGPT reviewed pull request #14 at `77d6fd3` and approved it with no blocking finding.
It read all nine changed paths against specification sections 2, 3.1 and 6.2, verified CI run 48204156847, and ran the board validator itself.
It did not run the Rust tests, and it did not reproduce the mutation and differential counts above, which remain author-reported.
It merged the pull request as `09a5922`.

What the review settled:

- The token and diagnostic interfaces are accepted, including the non-empty, source-ordered, single-phase error list.
- Reporting every lexical error in a file is permitted by O5.
- Escaping the path in a diagnostic header is accepted. Non-blocking follow-up: amend specification section 6.2 and ADR-0006 O4 before VTX-010 exposes diagnostics, with a precise escaping contract that also tells a file name containing escape-like text from an escaped character.
- For VTX-006: parser-assigned identities on expressions and declaring sites are accepted, and must not depend on spans.

A Claude subagent with fresh context read the change and ran about 25 probe inputs before the pull request was opened.
It is a same-vendor cross-check, **not** an independent review.
It found no input on which the lexer disagrees with sections 2, 3.1 or 6.2, and no panic, hang or out-of-bounds access.
Its findings, all applied:

- Medium: `Diagnostic::header` escaped only control characters, so U+2028, U+2029 and bidirectional or zero-width characters passed through, and the lexer echoed the offending character in its message. Both are fixed; see the security notes.
- Low: missing test cases for a comment that starts right after a token, a malformed number that also overflows, reserved words inside longer runs, and parenthesis depth across braces. Added.
- Low: the parser had to compare `len` with zero to recognise an inserted terminator. `Token::is_inserted_terminator` and `Token::end` were added.

### Follow-up: the escaping contract
The follow-up above is done: pull request #20 (branch `fix/VTX-004-header-escaping`), approved by ChatGPT at `e62c259` with no blocking finding and merged as `ccf61d4`. ChatGPT accepted all seven decisions and left three clarifications, which the pull request that marks VTX-006 done writes into the specification and ADR-0006.

- Specification section 6.2 has a new part, "Escapes in a diagnostic", and ADR-0006 O4 has an amendment that records why.
- `Diagnostic::header` now takes the path as `&Path`, not `&str`, because a path on Linux need not be UTF-8. A byte that is not well-formed UTF-8 is written `\x{hh}`.
- A backslash of the path is escaped too, as `\u{5c}`, so a backslash in the written path always begins an escape and the written form reads back to exactly one path. A backslash of the message is kept, so that ``unexpected character `\` `` still shows what was typed.
- Tests: the set of escaped characters is read from the table in the specification and compared with the code for every code point; 20,000 hostile byte strings are escaped and read back to the same bytes; thirteen deliberate bugs are each caught.
- A same-vendor cross-check (a Claude subagent, not an independent review) read the change before it was offered for review. It found no way to get a second line, a control sequence or a reordering character into a header, and seven smaller points; the pull request lists them with what was done about each.

## Next ready tasks and blockers
VTX-006 (syntax tree and parser, Claude) starts when this is merged.
It will carry the four points taken from the review of ADR-0007: spans with a start and an end on every node, one variant per syntactic form, identifiers kept apart from resolved symbols, and a parser-assigned identity on every expression and declaring site.

## Owner approval if applicable
Not required.

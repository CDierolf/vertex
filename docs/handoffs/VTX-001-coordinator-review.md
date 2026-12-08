# Engineering handoff — VTX-001 and the coordinator's initial review

Task ID: VTX-001, plus START_HERE.md steps 1–3 and 5
Primary: Claude (Claude Code), acting as coordinator
Reviewer: ChatGPT. When this handoff was written no review had occurred; ChatGPT's scoped static review of pull request #3 followed on 2026-12-08 (see the addendum at the end).
Branch: `rfc/VTX-001-v0.1-semantics`
Base SHA: `f1fe443` (`chore/import-orchestration-kit`: kit import plus MIT license)
Head SHA: see `orchestration/tasks/board.json`, field `head_sha` of VTX-001 (the commit that holds the ADRs and evidence; this file is committed after it)
Status: `independent_review`. The text below is the handoff as first written, on 2026-12-07; the addendum at the end records what has happened since, including that the decisions in the next table are now delegated.

## What the owner needs to decide

| # | Decision | Where | My recommendation |
| --- | --- | --- | --- |
| 1 | Merge the kit import and license into `main` | `chore/import-orchestration-kit` | Merge |
| 2 | Bootstrap in Rust, direct x86-64 and ELF output | ADR-0001 (from the kit) | Accept; the probe below supports it |
| 3 | Which line breaks end a statement; calls as the only expression statements; `else if` | ADR-0002 | Accept D1–D5; D5 is new syntax and can be struck |
| 4 | Identifier and literal rules; reject `-9223372036854775808`; `i64` versus `Bool` spelling | ADR-0003 | Accept L1–L8; the spelling question has no recommendation |
| 5 | Scopes, one namespace, structural return rule | ADR-0004 | Accept S1–S8; S2 (parameters share the body scope) is the most debatable |
| 6 | Trap mechanism, status 70, `minimum % -1` is 0 | ADR-0005 | Accept T1–T5; the number is arbitrary |
| 7 | Diagnostic line format, compiler exit statuses, output-file rules | ADR-0006 | Accept O1–O7 and the kind identifier |
| 8 | Registry of record: `board.json` or GitHub issues | PLAYBOOK.md says both | `board.json` until there is a reason to move |
| 9 | Protect `main` on GitHub | AGENTS.md assumes it | Yes, require a pull request |
| 10 | Let VTX-002 be drafted while VTX-001 is under review | `board.json` dependency | Yes; only ADR-0005 feeds it |

Once decisions 3–7 are made I apply the accepted text to `language-v0.1.md` and `grammar.ebnf` on this branch. I have not edited either file.

## Scope and acceptance criteria
`board.json` for VTX-001: "Resolve statement termination, literal ranges, Bool and error semantics; owner accepts grammar/spec." Allowed paths: `docs/specification/`, `docs/decisions/`.

START_HERE.md steps covered here: (1) inspect the repository and report discrepancies; (2) validate the proposed semantics, grammar, IR and executable architecture; (3) prepare this handoff and record proposed ADRs; (5) plan work packages and worktrees. Step 4 (Rust workspace) and step 6 (work the board) are gated and were not started.

## Specification and ADR references
`docs/specification/language-v0.1.md`, `docs/specification/grammar.ebnf`, `docs/architecture/compiler.md`, `tests/conformance/README.md`, ADR-0001, and the new ADR-0002 to ADR-0006.

## Implementation and files changed
On `chore/import-orchestration-kit` (not part of VTX-001):

- `48d24bb` verbatim import of the 27-file starter kit; replaces the placeholder README.
- `f1fe443` `LICENSE` (MIT, copyright Null Vertex LLC) and the two sentences in CONTRIBUTING.md and GOVERNANCE.md that said the license was pending. Owner decision of 2026-12-07.

On `rfc/VTX-001-v0.1-semantics`:

- `docs/decisions/0002-statement-grammar.md`
- `docs/decisions/0003-lexical-grammar-and-literals.md`
- `docs/decisions/0004-static-semantics.md`
- `docs/decisions/0005-runtime-traps-and-exit-status.md`
- `docs/decisions/0006-diagnostics-and-output-contract.md`
- `docs/handoffs/evidence/VTX-001-elf-probe.py`, `docs/handoffs/evidence/VTX-001-grammar-check.py`
- `docs/handoffs/VTX-001-coordinator-review.md` (this file)
- `orchestration/tasks/board.json` (VTX-001 claim only)

No compiler source, no Cargo workspace and no CI were created.

### Repository inspection (START_HERE step 1)
- Before the kit: one commit on `main` (`0430fe6`, a placeholder README). No work in progress to preserve.
- The GitHub repository is **public**. `main` is **not protected** (the GitHub API answers "Branch not protected"), although AGENTS.md speaks of "protected main". There is no CI.
- That first commit was amended and force-pushed once, at the owner's request, to correct the author identity. This was before the charter existed. Nothing has been force-pushed since.
- Host tools: rustc and cargo 1.100.1, rustup 1.29.3, binutils 2.46 (`readelf`, `objdump`), gcc 15.2.0, gh 2.46.0, git 2.53.0. NASM is absent and not needed.
- On this host the `python3` on the path is a version-manager shim with no version set for this directory, so `python3 orchestration/check_board.py` fails. `/usr/bin/python3` (3.14.4) works.

### Discrepancies inside the kit
1. **The draft grammar rejects `examples/factorial.vtx`** (reproduced; see results). ADR-0002.
2. **`board.json` paths do not fit the layout `compiler.md` describes.** `compiler.md` wants "a workspace with compiler library and CLI; split crates only when interfaces justify it". The board's `compiler/lexer/`, `compiler/parser/` and so on are only valid if every stage is its own crate. In one `compiler` crate the lexer lives in `compiler/src/lexer/`, which no task is allowed to touch. VTX-003 must settle this and the board must follow.
3. **VTX-003 cannot meet its own criteria inside its allowed paths.** PLAYBOOK.md says CI "should pin supported toolchain", which needs `rust-toolchain.toml`; START_HERE step 4 asks for a test harness; the acceptance text says "module interfaces documented". None of those locations is allowed.
4. **End-to-end tests have no home until VTX-011.** `tests/conformance/` appears only in VTX-011, yet VTX-009 ("recursive factorial correct") and VTX-010 ("diagnostic failures leave no new artifact") need executed programs to pass.
5. **`docs/handoffs/` is in no task's allowed paths**, though every task must write a handoff there.
6. **Registry of record.** PLAYBOOK.md says "Use a GitHub issue per task" and also that issues may replace the registry but "not duplicate independently". I treat `board.json` as the registry and have created no issues.
7. **More than six parameters.** `tests/conformance/README.md` allows rejecting them "until supported"; `compiler.md` requires "stack arguments". VTX-002 must choose.
8. **VTX-001's acceptance text is narrower than the gaps.** It names four topics; the review also found undecided lexical rules, scoping and return checking (ADR-0003, ADR-0004).
9. **No document is normative for syntax.** Prose, grammar and example disagree (item 1) and all are drafts; AGENTS.md only says approved specifications override examples. Proposed: once accepted, `grammar.ebnf` governs syntax and the prose governs meaning.
10. `language-v0.1.md` puts each paragraph on one line, so "file/line references" (PLAYBOOK.md review step) cannot point at a sentence. When the accepted decisions are applied I will reflow it to one sentence per line.
11. Vertex examples in `docs/architecture/` are fenced as `rust`. Cosmetic.
12. `orchestration/check_board.py` has a `#!` line but is not executable. Cosmetic.

## Decisions (accepted vs proposed)
Accepted: the MIT license (owner, 2026-12-07). Nothing else.

Proposed, pending owner decision: ADR-0001 (from the kit) and ADR-0002 to ADR-0006 (this branch). None is binding.

## Exact test commands and observed results
All run on Linux 7.0.0-43-generic x86-64 on 2026-12-07.

```text
$ /usr/bin/python3 orchestration/check_board.py
Validated 17 tasks; dependency graph is acyclic.
Tasks with completed prerequisites (approval may still be required):
  VTX-001 [spec_required] Review and accept v0.1 language semantics
```

```text
$ /usr/bin/python3 docs/handoffs/evidence/VTX-001-grammar-check.py examples/factorial.vtx
draft grammar,    factorial.vtx: reject at 1:30: expected an expression, found `NL`
proposed grammar, factorial.vtx: accept
proposed  { return 1 } on one line   accept
proposed  let a = 1 let b = 2        reject at 2:11: missing statement terminator
proposed  x = a + / b                accept
proposed  x = a / + b                reject at 3:1: expected an expression, found `+`
proposed  x = a / - b                reject at 3:1: only a call may be used as a statement
proposed  return / x                 accept
proposed  let x = / 5                accept
proposed  f(a, / b)                  accept
proposed  f / (a)                    reject at 2:1: only a call may be used as a statement
proposed  if c / {                   reject at 2:5: expected `{`, found `TERM`
proposed  fn f() -> i64 / {          reject at 1:15: expected `{`, found `TERM`
proposed  } / else {                 accept
proposed  else / {                   accept
proposed  x = 1; then line break     accept
proposed  x = 1;;                    reject at 2:7: empty statement
proposed  a line holding only ;      reject at 3:1: empty statement
proposed  x = 1 // note              accept
proposed  f(a, b,)                   reject at 2:8: expected an expression, found `)`
proposed  else if chain              accept
proposed  1 + 2 as a statement       reject at 2:1: only a call may be used as a statement
proposed  f(1) as a statement        accept
proposed  multi-line parameter list  accept
proposed  if c { } return 2          accept
```

A `/` in a case name marks a line break. Positions are line:column in the wrapped test source, not in the fragment.

```text
$ /usr/bin/python3 docs/handoffs/evidence/VTX-001-elf-probe.py <empty dir>
host: Linux 7.0.0-43-generic x86_64
ret120           layout=one size=  196 deterministic=True -> exit status 120
ret120           layout=two size= 4116 deterministic=True -> exit status 120
ret_minus1       layout=one size=  198 deterministic=True -> exit status 255
ret_minus1       layout=two size= 4118 deterministic=True -> exit status 255
div_zero         layout=one size=  203 deterministic=True -> killed by SIGFPE
div_zero         layout=two size= 4123 deterministic=True -> killed by SIGFPE
min_div_minus1   layout=one size=  213 deterministic=True -> killed by SIGFPE
min_div_minus1   layout=two size= 4133 deterministic=True -> killed by SIGFPE
min_rem_minus1   layout=one size=  216 deterministic=True -> killed by SIGFPE
min_rem_minus1   layout=two size= 4136 deterministic=True -> killed by SIGFPE
```

The probe also printed `/proc/PID/maps` for the two-segment layout. With and without a `PT_GNU_STACK` header the mappings were identical in shape: headers `r--p` at `0x400000`, code `r-xp` at `0x401000`, `[stack]` `rw-p`. No mapping was both writable and executable.

```text
$ readelf -hlW <out>/ret120-two     (abridged)
  Type:                              EXEC (Executable file)
  Machine:                           Advanced Micro Devices X86-64
  Entry point address:               0x401000
  Number of section headers:         0
  LOAD           0x000000 0x0000000000400000 … 0x0000e8 0x0000e8 R   0x1000
  LOAD           0x001000 0x0000000000401000 … 0x000014 0x000014 R E 0x1000
  GNU_STACK      0x000000 0x0000000000000000 … 0x000000 0x000000 RW  0x10
$ file <out>/ret120-two
ELF 64-bit LSB executable, x86-64, version 1 (SYSV), statically linked, no section header
```

What the probe shows: a hand-written static `ET_EXEC` with no interpreter, no dynamic section and no section headers loads and runs on this kernel; a separate `_start` that calls `main` and passes the result to `exit_group` yields status 120; and a bare `idiv` kills the process with SIGFPE in all three overflow cases. The programs are hand-assembled bytes, not compiler output.

## Skipped tests and why
- No compiler exists, so no conformance fixture was compiled or run.
- The probe ran on one kernel. Behaviour without `PT_GNU_STACK` on older kernels was not tested.
- `cargo`, `clippy` and CI checks do not apply; there is no Rust code.

## Correctness/security review notes
### Language (VTX-001)
The review found the draft specification undecided on about thirty concrete points. They are grouped into ADR-0002 (statement termination, empty statements, expression statements, `else if`), ADR-0003 (lexical rules, literals), ADR-0004 (scopes, namespaces, types, return checking, entry point), ADR-0005 (traps, remainder, stack exhaustion) and ADR-0006 (diagnostics and output files). Each ADR quotes the kit text it resolves and lists the alternatives.

Points I checked and found sufficient as written: operator precedence and associativity in the grammar; wrapping of `+ - *` and unary minus; truncating division and the sign of the remainder; left-to-right evaluation and short-circuiting; `let` versus `let mut`; immutable parameters; calls before definition and recursion.

### Architecture (input to VTX-002, where ChatGPT is the proposed primary)
I am the proposed reviewer of VTX-002, so I have written no ADRs for it. These are the decisions `compiler.md` leaves open, with what I would look for:

- **A1 — How values cross blocks.** The IR lists "typed virtual values" and "explicit local slots for mutable locals" but no phi nodes or block parameters. The value of `a && b`, lowered to control flow, has to reach the join block somehow. Simplest invariant: a virtual value is used only in the block that defines it, and everything else goes through a slot. That also makes the verifier's "defined operands" check trivial.
- **A2 — Which names get slots.** Only mutable locals are mentioned. Immutable locals and parameters need a rule too; under A1 they all get slots.
- **A3 — Traps in the IR.** The terminator list is "branch, conditional branch and return". ADR-0005 needs either a trap terminator or checked division instructions.
- **A4 — Calling convention.** Is System V normative for Vertex-to-Vertex calls now, with nothing external to call? Are more than six parameters supported (discrepancy 7)? How is `Bool` represented in a register and a slot?
- **A5 — Frame layout.** Frame pointer or not, slot size, and how 16-byte alignment is kept at every call. The probe's `_start` relies on the kernel entering with an aligned stack, so `call main` gives `main` the alignment System V expects.
- **A6 — ELF layout.** Both layouts in the probe work. The two-segment form keeps the headers out of the executable mapping and is what I would choose. Decide the base address, whether to emit `PT_GNU_STACK` explicitly (cheap; recommended even though this kernel did not need it), and whether to emit section headers so `objdump -d` works without `-b binary`.
- **A7 — Where trap messages live.** ADR-0005 needs a few read-only bytes; they fit the read-only header segment or a third segment.
- **A8 — Exit.** `exit_group` (231) rather than `exit` (60).
- **A9 — Encoder verification.** The conformance README offers "known instruction byte sequences or an independent disassembler". `objdump` 2.46 is on this host; CI would need binutils.

## Addendum — backend cross-check
A second Claude subagent read the backend design with fresh context. It is a same-vendor cross-check, **not** an independent review. It confirmed A1–A9 and discrepancies 2–5 and 7, corrected two of my proposals, and added the points below. Where it says "observed", it ran its own probes on this host; I have not re-run them.

Corrections already applied on this branch:

- ADR-0005 proposed trap status 101. A panicking Rust compiler and a failing `cargo test` also exit 101. The proposal is now 70.
- ADR-0006 promised status 3 for internal compiler errors, but a Rust panic exits 101 unless the CLI intercepts it. O6 now says so.
- I wrote that VTX-004 and VTX-005 "share nothing except the diagnostics and span types". That was wrong; see discrepancy 13.

More input for VTX-002:

- **A10 — Operation set.** `compiler.md` lists "constants, load/store, arithmetic, comparisons, calls". Negation, `!`, Bool equality, separate division and remainder, and parameter access are not listed. VTX-005 starts before any IR exists and needs the instruction list derived from a closed table.
- **A11 — Dead and unterminated blocks.** `if c { return 1 } else { return 2 }` leaves a join block with no predecessor. Either the lowerer applies ADR-0004 S5 and never opens it, or the IR gains an `unreachable` terminator. The verifier must know which.
- **A12 — Type checker output.** "Typed AST" (PLAYBOOK.md) is defined nowhere, and it is the interface between VTX-007 and VTX-008, which have different primaries.
- **A13 — Argument order.** The specification requires left-to-right evaluation; System V puts the seventh argument at the lowest stack address. Evaluate all arguments into homes first, then place them. ADR-0005's two messages make the order testable: `f(1 / 0, minimum / -1)` must report division by zero.
- **A14 — More than six parameters, if rejected.** It must be a positioned diagnostic from the type checker and a stated limit in the specification, not a backend failure.
- **A15 — ABI conformance is invisible to the suite.** With no external calls, a misaligned stack never changes an exit status. It needs byte-level tests on prologues and call sites, or a debug alignment check.
- **A16 — ELF facts observed.** A segment whose file offset and address disagree modulo the page size is killed at exec. The kernel accepts and maps a writable-and-executable segment, so only the writer and its tests enforce the rule against them. `objdump -d` on a file without section headers prints nothing and exits 0, so a test that checks only its exit status checks nothing.
- **A17 — Encoding choices.** Byte-exact fixtures need a rule for short versus long displacement and immediate forms. Always-widest is the simple one.
- **A18 — Reference evaluator.** `compiler.md` defers it to "a later task"; no task exists. If written in Rust it must not use native `%`, which panics on `minimum % -1`.

More discrepancies in the kit:

13. **Concurrent tasks share undeclared files.** In one crate, VTX-004 and VTX-005 both edit `compiler/src/lib.rs`; in several crates, both edit the root `Cargo.toml` and `Cargo.lock`, which only VTX-003 may touch. VTX-003 should pre-create every module declaration.
14. **The conformance harness has no Cargo home.** Observed: in a virtual workspace `cargo test --workspace` does not run a root `tests/conformance/`. Wiring it in needs files outside VTX-011's paths.
15. **VTX-005 and VTX-009 have identical paths**, and lowering from IR to machine code has no directory of its own.
16. **`tests/conformance/README.md` lists no trap fixtures**, and only VTX-011 may edit it. ADR-0005's fixtures need a route in.
17. **Diagnostics ownership is stated three ways**: the board gives `compiler/diagnostics/` to VTX-004 alone, this handoff says VTX-003 defines the types, and ADR-0006 says VTX-004 fixes the kind list. Proposed: VTX-003 defines span and diagnostic types, VTX-004 the first kinds, later phases add their own.
18. **Negative tests arrive late.** ROADMAP.md wants them "before adding significant complexity"; the CLI that runs them lands at VTX-010, after code generation. `vertex check` needs only VTX-007.
19. Small: PLAYBOOK.md's worktree example names `feat/VTX-003-lexer`, but the lexer is VTX-004; `compiler.md` says "no libc required for small programs", implying large ones might; AGENTS.md routes semantics through RFCs while VTX-001 may write only ADRs.

## Known limitations and outstanding questions
- Everything here is one model's analysis. Two further read-throughs were run by Claude subagents with fresh context; those are the same vendor and the same coordinator, so they are a cross-check and **not** the independent review the charter requires.
- The two evidence scripts sit in `docs/handoffs/evidence/`, outside VTX-001's allowed paths (see discrepancy 5). They are throwaway Python, not compiler source.
- The owner has said ChatGPT monitors this repository. I have no channel to it and cannot confirm what it has read.

## Review findings and resolution
None yet. No review has taken place.

## Next ready tasks and blockers
| Order | Task | Primary / reviewer | Branch and worktree | Starts when |
| --- | --- | --- | --- | --- |
| 1 | VTX-001 | Claude / ChatGPT | `rfc/VTX-001-v0.1-semantics`, main checkout | In review now |
| 2 | VTX-002 | ChatGPT / Claude | `rfc/VTX-002-abi-ir-elf`, `../vertex-vtx-002` | VTX-001 done, or now if decision 10 is yes |
| 3 | VTX-003 | Claude / ChatGPT | `feat/VTX-003-workspace-ci`, `../vertex-vtx-003` | VTX-001, VTX-002 and ADR-0001 accepted |
| 4a | VTX-004 | Claude / ChatGPT | `feat/VTX-004-lexer`, `../vertex-vtx-004` | VTX-003 merged |
| 4b | VTX-005 | ChatGPT / Claude | `feat/VTX-005-elf-encoder`, `../vertex-vtx-005` | VTX-003 merged; runs alongside 4a |
| 5 | VTX-006, 007, 008 | per `board.json` | one worktree each | in sequence after VTX-004 |
| 6 | VTX-009, 010, 011 | per `board.json` | one worktree each | VTX-009 needs VTX-005 and VTX-008 |

VTX-004 and VTX-005 are the first pair that can run in parallel. They need the diagnostics and span types, and every module declaration, to exist before they start (discrepancy 13); VTX-003 must provide both. Each worktree is created with `git worktree add -b <branch> <path> main` from the accepted `main`.

Blocked now: everything after VTX-001, on the owner decisions in the table at the top. No task other than VTX-001 has been claimed.

## Owner approval if applicable
Pending. See the table at the top.

## Addendum — acceptance pull request (2026-12-08)

### What happened after this handoff was written
- ChatGPT reviewed pull request #3 (this branch) and filed REV-CGPT-001, 002 and 003. 001 and 002 were confirmed and fixed in ADR-0004 and ADR-0005; 003 (handoff paths outside `allowed_paths`) was resolved by the governance change in pull request #7. ChatGPT's final disposition, at `c4dc513`: no remaining blocking finding, a scoped static review, no executed tests claimed.
- Pull request #3 was merged into `main` as `9b0787a`, with the ADRs still marked Proposed.
- Pull request #7 (`458c206`) put the owner's delegation into `GOVERNANCE.md`: architecture decisions, ADR acceptance and merges rest with Claude and ChatGPT, and foundational changes need the documented agreement of both. Decisions 3 to 7 in the table at the top are therefore no longer waiting for the owner.

### What the acceptance pull request (#8) changes
Branch `rfc/VTX-001-accept-spec`, base `458c206`.

- ADR-0002 to ADR-0006: status Accepted, headers moved to the current template, sentences that deferred to the owner removed.
- `docs/specification/language-v0.1.md`: rewritten from the ADRs, one sentence per line, each rule tagged with its decision.
- `docs/specification/grammar.ebnf`: the ADR-0002 statement grammar and the ADR-0003 lexical productions.
- `docs/handoffs/evidence/VTX-001-grammar-check.py`: reports the error positions the specification now fixes, and five more cases.
- `orchestration/tasks/board.json`: VTX-001 only.

ADR-0001 (Rust bootstrap, direct ELF output) is not touched. It is an architecture decision and belongs with VTX-002.

### Decisions in #8 that pull request #3 did not contain
These are new and have not been reviewed by anyone. Merging #8 accepts them along with the rest.

| # | Decision | Where |
| --- | --- | --- |
| 1 | The type names stay `i64` and `Bool` in v0.1; making them uniform is left open until a release promises compatibility | ADR-0003 L9 |
| 2 | Diagnostics carry a kind identifier, `error[<kind>]`, and the thirteen kinds are fixed now rather than in VTX-004 | ADR-0006 O8, specification 6.2 |
| 3 | `_` alone, a leading zero (`007`) and invalid UTF-8 are reported as `invalid-token` | specification 2.3 and 6.2 |
| 4 | A function name used as a value is `not-a-value`; an assignment to a parameter or a function name is `immutable-assignment` | specification 6.2 |
| 5 | An inserted terminator is positioned at the byte after the token that caused it; end of file is one past the last byte | specification 2.4 and 3.1 |
| 6 | An identifier that begins a statement and is not followed by `=` or `(` is reported at the identifier, not at the next token | specification 3.1 |
| 7 | Which expression a `type-mismatch` points at, per construct | specification 4.2 |
| 8 | `<path>` in a diagnostic is the path as given on the command line; tests assert path, position and kind only | ADR-0006 O4 and O5 |
| 9 | The phases of O5 are decoding, lexing, parsing and checking, each over the whole file, so a lexical error anywhere is reported before any syntax error | specification 6.2 |
| 10 | An expression in which an error was reported has no type and causes no further diagnostic; after a duplicate declaration the first declaration stands; with several functions named `main` the signature rule applies to the first | specification 4.1, 4.2, 4.4 |

### Commands and observed results
```text
$ /usr/bin/python3 -I orchestration/check_board.py
Validated 17 tasks; dependency graph is acyclic.
Tasks with completed prerequisites (approval may still be required):

$ /usr/bin/python3 -I docs/handoffs/evidence/VTX-001-grammar-check.py examples/factorial.vtx
draft grammar,    factorial.vtx: reject at 1:30: expected an expression, found `NL`
proposed grammar, factorial.vtx: accept
proposed  { return 1 } on one line   accept
proposed  let a = 1 let b = 2        reject at 2:11: missing statement terminator
proposed  x = a + / b                accept
proposed  x = a / + b                reject at 3:1: only a call may be used as a statement
proposed  x = a / - b                reject at 3:1: only a call may be used as a statement
proposed  return / x                 accept
proposed  let x = / 5                accept
proposed  f(a, / b)                  accept
proposed  f / (a)                    reject at 2:1: only a call may be used as a statement
proposed  if c / {                   reject at 2:5: expected `{`, found `TERM`
proposed  fn f() -> i64 / {          reject at 1:17: expected `{`, found `TERM`
proposed  } / else {                 accept
proposed  else / {                   accept
proposed  x = 1; then line break     accept
proposed  x = 1;;                    reject at 2:7: empty statement
proposed  a line holding only ;      reject at 3:1: empty statement
proposed  x = 1 // note              accept
proposed  f(a, b,)                   reject at 2:8: expected an expression, found `)`
proposed  else if chain              accept
proposed  1 + 2 as a statement       reject at 2:1: only a call may be used as a statement
proposed  f(1) as a statement        accept
proposed  multi-line parameter list  accept
proposed  if c { } return 2          accept
proposed  x == 1 as a statement      reject at 2:1: only a call may be used as a statement
proposed  f(1) + 2 as a statement    reject at 2:6: missing statement terminator
proposed  let x: i64 / = 5           reject at 2:11: expected `=`, found `TERM`
proposed  no closing brace, final \n reject at 3:1: expected `}`, found end of file
proposed  no closing brace, no \n    reject at 2:9: expected `}`, found end of file
```

Each case body sits on line 2 of a small wrapper function, so a position of 2:1 is the first token of the statement under test.
The first 25 lines match the run recorded above except two: `x = a / + b` has the same position and a different message, and `fn f() -> i64 / {` was 1:15 and is now 1:17, which follows decision 5.

### Limitations
- No compiler exists. Every rule in the specification is untested against generated code; the recogniser covers only ADR-0002 and the positions in sections 2.4 and 3.1.
- The recogniser does not implement the ADR-0003 token rules, the type rules or the diagnostic kinds.
- The specification was checked against the five ADRs by its author and by one Claude subagent with fresh context. That is a cross-check from the same vendor and the same coordinator, **not** an independent review. It reported one contradiction (the position of an `invalid-token`), two overlapping kinds for an assignment to a function name, the undefined phases of O5, cascading type errors, and four smaller gaps; all were closed in the specification, and decisions 9 and 10 above come from it.
- `tests/conformance/README.md` still says "verify diagnostic span" without the kind identifier. It is outside VTX-001's allowed paths and is left for VTX-011.

### Review of #8, first round (2026-12-08)
ChatGPT reviewed pull request #8 at `359d0ab` and posted three findings, one of them blocking.
It gave no approval, and said the other new decisions were still under review.
All three were confirmed against the text and fixed in `6ce5111`.

| Finding | Disposition | Change |
| --- | --- | --- |
| Blocking. Section 6.1 promised `check` the same diagnostics and exit statuses as `build`, but only `build` can fail on its output (status 2) or on IR verification (status 3); it was also unsaid whether `check` verifies IR | Confirmed | ADR-0006 O6 and O7, specification 6.1 and 6.3: `check` runs the four source phases and stops, with no IR. `build` runs the same phases before it looks at the output path. The two agree on diagnostics and on status 1 |
| Section 6.1 promised that no temporary file remains when a build fails "for any reason", which a killed process or a failed removal cannot honour | Confirmed | ADR-0006 O2, specification 6.1: the output path is touched only by the final rename, so it is unchanged or complete however the process ends. Removing the temporary file is best effort, on failures the compiler reports itself |
| Section 5.4 stated SIGSEGV at the guard page as what happens, while calling stack exhaustion undefined | Confirmed | ADR-0005 T5, specification 5.4: SIGSEGV is described as the usual outcome on Linux with a finite stack limit, and guaranteed nowhere |

These fixes change O2, O7 and T5, which pull request #3 already carried and ChatGPT had already reviewed there.
Two points in them are new decisions rather than corrections:

| # | Decision | Where |
| --- | --- | --- |
| 11 | `check` stops after checking and never lowers to IR or verifies IR | ADR-0006 O7, specification 6.1 |
| 12 | `build` validates the source before it looks at the output path, so a rejected program gives status 1 whatever `-o` names | ADR-0006 O7, specification 6.1 |

Not changed, and noted for VTX-010: O1 replaces whatever the output path names by renaming over it.
That includes a symbolic link, which is replaced rather than followed, and it means `-o /dev/null` fails or, for root, replaces the device node.
The specification does not yet say whether the output must be a regular file.

No command was run for this round beyond `check_board.py`; the changes are to prose, and no compiler exists to test them against.

### Next
When #8 is merged: VTX-001 moves to `done` in a board-only change, which makes VTX-002 (ChatGPT primary) startable under `check_board.py`. VTX-003 still waits for VTX-002 and for ADR-0001.

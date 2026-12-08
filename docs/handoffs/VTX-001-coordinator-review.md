# Engineering handoff — VTX-001 and the coordinator's initial review

Task ID: VTX-001, plus START_HERE.md steps 1–3 and 5
Primary: Claude (Claude Code), acting as coordinator
Reviewer: ChatGPT (proposed). **No review by ChatGPT or anyone else has occurred.**
Branch: `rfc/VTX-001-v0.1-semantics`
Base SHA: `f1fe443` (`chore/import-orchestration-kit`: kit import plus MIT license)
Head SHA: see `orchestration/tasks/board.json`, field `head_sha` of VTX-001 (the commit that holds the ADRs and evidence; this file is committed after it)
Status: `independent_review`. Waiting for an independent review and for owner decisions.

## What the owner needs to decide

| # | Decision | Where | My recommendation |
| --- | --- | --- | --- |
| 1 | Merge the kit import and license into `main` | `chore/import-orchestration-kit` | Merge |
| 2 | Bootstrap in Rust, direct x86-64 and ELF output | ADR-0001 (from the kit) | Accept; the probe below supports it |
| 3 | Which line breaks end a statement; calls as the only expression statements; `else if` | ADR-0002 | Accept D1–D5; D5 is new syntax and can be struck |
| 4 | Identifier and literal rules; reject `-9223372036854775808`; `i64` versus `Bool` spelling | ADR-0003 | Accept L1–L8; the spelling question has no recommendation |
| 5 | Scopes, one namespace, structural return rule | ADR-0004 | Accept S1–S8; S2 (parameters share the body scope) is the most debatable |
| 6 | Trap mechanism, status 101, `minimum % -1` is 0 | ADR-0005 | Accept T1–T5; the number is arbitrary |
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

VTX-004 and VTX-005 are the first pair that can run in parallel. They share nothing except the diagnostics and span types, which VTX-003 must define first. Each worktree is created with `git worktree add -b <branch> <path> main` from the accepted `main`.

Blocked now: everything after VTX-001, on the owner decisions in the table at the top. No task other than VTX-001 has been claimed.

## Owner approval if applicable
Pending. See the table at the top.

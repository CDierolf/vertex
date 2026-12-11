# Engineering handoff — VTX-026, a standard stream closed when the compiler starts: decision record

Task ID: VTX-026
Primary: Claude (implementer agent)
Reviewer: all same-vendor agent reviews, not independent ones.
- First step, pull request #67, merged as `c3c769c`: a Claude reviewer agent requested changes on `6ce9f6a` (F1 to F3). On `43b98dc` a Claude specification guardian agent did not pass the head and the same reviewer agent approved it with nonblocking suggestions (R2-1 to R2-4). On `f31f127` the guardian agent did not pass the head and the reviewer agent requested changes (R3-1 to R3-4). On `05fa18e` the guardian agent found that the record may merge as Proposed once a reviewer agent approves that head, and the reviewer agent approved it with nonblocking suggestions (R4-1 to R4-3).
- Second step, pull request #71, merged as `5d5106a`, which accepted W1. On `dfe935d` a Claude specification guardian agent found it ROUTINE and a Claude reviewer agent requested changes (R1 to R4). On `66bad55` the same guardian agent found it ROUTINE and the same reviewer agent approved it with nonblocking suggestions (R1, R2). What they left owed is issue #70.
- Third step, pull request #75, this revision: no agent had reviewed it when it was written; the reports on it are comments on that pull request.

Branch: `docs/VTX-026-fix-put-forward`
Base SHA: `40e4b18`, the coordinator's board commit on `main` at `a3da935` (pull request #73).
Head SHA: the commit that adds this revision. The coordinator records the head in the board.
Status: third step, for review. ADR-0012 has three answers and one defect that is not an answer:
- W1, what the accepted text already decides: accepted in pull request #71. This revision corrects one sentence of its first item about what the command does, not how C13 reads, and asks the reviewers to agree.
- W2, a path that names a descriptor closed when the compiler starts, and W4, the fix of issue #69 with the amendment of ADR-0011 X3 it needs: put forward together for acceptance in pull request #75, by the first row. Each is accepted, and in force, once that pull request merges, and not before, with a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of the exact head, and the owner told, who may overrule either. W2's text and the header change are applied to the specification in the same pull request.
- W3, not an answer: the defect of issue #69. The owner has decided that v0.1 is not released with it; W4 is the fix proposed.

**The command does not yet do what W2's new text says.** The command at this head is the command of `c3c769c`, unfixed. Where `/dev/null` can be opened it does what W2's text allows (E1, E26). Where it cannot, with standard error closed and descriptors 0 and 1 open, `check l2` and `build ok.vtx -o l2` are ended by SIGABRT (E24), against the text's sentence on C13. That is the defect of issue #69, and it stays so until the change that implements W4 merges and is verified. This handoff says so, as the RFC skill's third row asks of an implementation that follows an answer only as proposed, and the handoff of every step until then must say it too. Issue #69 stays open until the fix merges and is verified.

## Scope and acceptance criteria
The board's acceptance of VTX-026 at `40e4b18` (quoted in part):

> The acceptance, with any specification text, merges in its own pull request before any code is written; the command changes, tests first, only if the accepted answer needs it. […] By the coordinator's choice this task carries the fix. The proposal for it is an answer of ADR-0012, put forward together with W2 by the first row, because what a descriptor closed at the start holds in the fixed command decides what W2's text can say, and with an amendment of X3 of ADR-0011 if the fix adds unsafe; it weighs what ADR-0012 lists under "The proposal for the fix", and it is accepted, with any specification text, in its own pull request before any code is written. The command is then changed, tests first. With this, the task is done when W2 has been accepted, or rejected with the reason recorded, and the fix that answer names is merged with its tests and the evidence that answer requires, so that issue #69 can be closed as verified.

This third step:
- **puts W4 forward**, the fix of issue #69, by the first row, in ADR-0011's form of pull request #66, with every option weighed against `PILLARS.md`'s order, the fillers measured, the recommendation, the runner-up and what would change it; the amendment of ADR-0011 X3 word for word; the safety argument; what is not fixed; the evidence the implementing step must bring; and every path it needs;
- **decides W2 again** with the fix in view, puts it forward with W4, closes the gap at C13, and applies its text and the header change to the specification;
- **makes what issue #70 lists as owed** after the reports on `66bad55` and pull request #73 (S1; S3 is the coordinator's);
- **brings up to date** W1's one sentence, W3, the header, "Decision authority", "Reviewers", "Decision evidence", "Supersedes", "Applying the texts", the limitation statement, "Follow-up", "Amendments", "Consequences", "Not established", "Validation" and "Review".

What it writes: `docs/decisions/0012-closed-standard-streams.md`, `docs/specification/language-v0.1.md` (the header's lines 4 and 5, and one paragraph in section 6.3) and this file. What it does not write: no code, nothing under `tools/cli/`, not the board, not ADR-0010 or ADR-0011, not `Cargo.toml` or `Cargo.lock`, nothing under `.claude/`.

**The task is not done.** It is done when W2 and W4 are accepted, or refused with the reason recorded, and the fix is merged with its tests and the evidence W4 lists, so that issue #69 can be closed as verified.

## Specification and ADR references
- `docs/specification/language-v0.1.md`, the same file at `7ed51a8`, `c3c769c` and `40e4b18` (`git diff --quiet`, exit 0): its header; section 6.1 (C2, C3, C4, O7, O1, O2, C8, C9); section 6.2 (C5, the table of kinds); section 6.3 (O6's table, C13's paragraph, the last paragraph).
- ADR-0010: C2, C13, C16, requirements 1 and 6. ADR-0006 O5, O6, O7. ADR-0009 Z2, Z4.
- ADR-0011: X3 (lines 722 to 835 at this base), its "Why it is sound" (lines 311 to 322), its items 1 to 7 of the check, "What the owner is told at acceptance" (its fifteen points), "Amended since acceptance", X5; the test of the sources as merged: `tools/cli/tests/source_rules/rules.rs` (`IN_THE_EXCEPTION`, `LISTED`, `CALL_NAMES`), `pinned.rs` (`PINNED`, `PINNED_MANIFEST`), `tools/cli/xfsz/src/lib.rs`, `tools/cli/xfsz/Cargo.toml`, `tools/cli/src/main.rs`; the root `Cargo.toml`'s comments.
- Issue #69 and the coordinator's dispositions on it (points 1 to 10, the owner's answers); issue #70 with the coordinator's two comments after `66bad55` and after pull request #73; pull requests #71 and #73 (read with `gh … --json`, kept as `w4/issue-69.json`, `w4/issue-70.json`, `w4/pr-71.json`, `w4/pr-73.json`).
- `.claude/skills/vertex-rfc/SKILL.md` (the first and third rows), `.claude/skills/vertex-task/SKILL.md`, `.claude/skills/vertex-review/SKILL.md`, `.claude/agents/vertex-implementer.md` (each says the exception holds one function or one call), `GOVERNANCE.md`, `PILLARS.md` (line 17), `AGENTS.md`, `CLAUDE.md` rule 8.
- VTX-026's and VTX-011's board objects at `40e4b18`.

## Implementation and files changed
- `docs/decisions/0012-closed-standard-streams.md`: W4 added; W2 decided again; the rest as listed under "Scope" and in the record's "Review", under "At `66bad55`".
- `docs/specification/language-v0.1.md`: W2's paragraph after C13's in section 6.3, and the header's two changes, exactly as the record quotes them (E13 again, `cmp` exit 0).
- `docs/handoffs/VTX-026-closed-streams.md`, this file, rewritten for this step.

Nothing else tracked was changed. `orchestration/checks.sh` used the worktree's ignored `target/`.

## Decisions (accepted vs proposed)
Nothing is accepted by this revision. W2 and W4 are put forward; they are accepted only when pull request #75 merges.

The decisions a reviewer should question:
1. **The fix: a constructor in the exception, with a safe body, and recognition in safe code (W4; try-069's P3R).** Runner-up: the same without recognition (P3). Rejected with their strongest case stated: foreign calls and a stream socket (P1), `#![no_main]`, a launcher, and a change of text instead.
2. **A datagram socket, not a stream socket.** One `unsafe` token instead of seven; the cost is that a read of the descriptor waits where a stream socket's fails at once. The command reads no standard descriptor itself. A non-blocking variant was not built.
3. **Always fill, not only where `/dev/null` cannot be opened**, on the first pillar: the command then reads and writes no file at `/dev/null` on a descriptor closed at its start. It changes 60 of E1's 250 rows where filling only as a fallback changes none.
4. **Recognition through `/proc/self/fdinfo`** and close-on-exec, which a parent cannot hand over. Without `/proc/self/fdinfo` the command falls back to P3's outcomes, which W2 allows.
5. **W2 (c'), not (a).** (a) is false of the fixed command where its socket cannot be made (E30) and where `/proc/self/fdinfo` cannot be read (E33). (c') adds a fourth alternative, a non-regular file of the compiler's own that cannot be opened through the path, and lets the compiler take a path to it as naming nothing.
6. **W2's clause:** "of its own accord" dropped, so that the loader's log under `LD_DEBUG_OUTPUT` (E32) is allowed on purpose; code the environment puts into the process, such as `LD_PRELOAD`, taken out of "the compiler's own code" and its files allowed; "its dynamic loader included".
7. **The gap at C13 closed** by one sentence of W2's text, and the reading that an end by a signal departs from C13 whatever status C13 keeps.
8. **The amendment of X3:** counts 3 and 2, `link_section` allowed once in the exception, `no_mangle` and `export_name` listed, the pinned texts and the manifest's two sentences reworded; items 3 to 7 unchanged; `main` unchanged.
9. **W1's sentence corrected** ("unless a file is already open there"), which says what the command does, not how C13 reads.
10. **The reference of E25's counts is mine:** `analyse.py`'s "names nothing", with `--help` 2, not the accepted text, which allows more.
11. **An `O_PATH` descriptor on 2 with 0 and 1 open where `/dev/null` cannot be opened:** I read C13's first sentence as deciding that the abort departs. Not one of W1's items.
12. **Secure-execution mode without `/dev/full` or `/dev/null`:** a SIGSEGV in the loader that no change of the command reaches, and with standard error alone closed a departure from C13. Flagged for the coordinator to put to the owner, not decided here.
13. **The namespace test fails, and does not skip, where `unshare -r -m` is refused.**

## Exact test commands and observed results
No code changed, so no test was written, and no expectation was written before an implementation in the repository. W4's "The evidence" specifies the tests of the implementing step, with their expected statuses, before any of its code exists. The candidate fixes were patches built and run outside the repository.

**Where.** Scripts and outputs are in `/tmp/claude-1000/s/949422902579/scratchpad/try-069/`, a memory-backed `tmpfs` outside the repository that does not outlive the machine's session. `RESULTS.md` there summarises the runs; its section B says "9 rows" of output links replaced, which is 8 (E26). Every run of the command, of a candidate or of a probe went through `orchestration/capped`, with `timeout`; the namespace runs used `unshare -r -m` inside `capped`. Builds used one target directory, `try-069/target/`, with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`. Source: `c3c769c` (worktree `try-069/wt/`, nothing committed). `rustc 1.100.1 (20ddd0171 2026-11-25)`, glibc 2.43, Linux 7.0.0-43 (`env.txt`, `build.txt`).

**Binaries** (`bin/`, each with its SHA-256 in `bin/*.sha256`): base, `c3c769c` (`52b4471a98edde82…`, the first step's); proto (fill and recognition chosen by test-only variables); P1 (foreign calls, stream socket); P2b (P1 with recognition); P1s (safe body, datagram socket, with an atomic store); P2s (P1s with recognition); P3 (the exception's text of W4) and P3R (P3 with recognition), debug and release. Patches: `patches/*.patch`, `w4/p3.patch`, `w4/p3r.patch`; `w4/p3-xfsz-lib.rs` is the exception's text (SHA-256 `cfeb52c78e821519…`). Both of W4's patches apply at `40e4b18` (`w4/patches-at-40e4b18.txt`).

| Run | What it shows | Script | Output |
| --- | --- | --- | --- |
| E25 | the matrix: 21 command lines × 8 sets of closed descriptors, in six environments (`/dev` as the host has it; in a namespace, no `/dev/null`, a directory, a dangling link, the device on a `nodev` mount, a file of mode 000), for every candidate | `m/ns-matrix.sh`, `m/case.sh`, `m/openrw.c`; `m/run-all.sh`, `m/run-p.sh`, `m/run-p2.sh`, `m/run-p3.sh`; `m/analyse.py` | `m/out2/` to `m/out5/` (`by-case.txt`, `shortfalls.txt`); void and kept: `m/out-void/`, `m/out/` |
| E26 | E1's 250 cases again, for base and each candidate | `e1/run-e1.sh` with try-026's `e1-matrix.sh` and `e1-case.sh`, changed only to take the binary and the output directory | `e1/out-*.txt`, `e1/e1-compare.txt`, `e1/e1-compare-safe.txt`, `e1/e1-changed-rows.txt`; `w4/e1-p3.txt`; the 60 rows: `w4/e1-socketR-rows.txt` |
| E27 | what each filler is to the kernel and the runtime: `poll`, read, write, open through `/proc/self/fd/N`, `stat`, identity | `s3/kinds.c`, `s3/ident.c`, `s3b/dgram.c` | `s3/s3-kinds-dev.txt`, `s3/s3-identity.txt`, `s3b/s3b-dgram.txt` |
| E28 | the order before `main` (dynamic, static-pie, static, `panic=abort`); the routes without `unsafe`; `#![no_main]`; secure-execution mode on a probe with a file capability; the loader's `hlt` | `s1/order.rs`, `s1/order-mark.rs`, `s1/secure-inner.sh`, `s1/secure-mark.sh`, `s1/routes/*.rs`, `s2/nomain.rs` | `s1/s1-order-trace.txt`, `s1/r-order-*.txt`, `s1/s1-secure-dev.txt`, `s1/s1-secure-nodev.txt`, `s1/s1-secure-mark.txt`, `s1/s1-loader-devfull.txt`, `s1/ld-dis.txt`, `s1/s1-routes.txt`, `s2/s2-nomain.txt`, `s2/s2-flush.txt` |
| E29 | limits on open files, `O_PATH` from the parent, secure-execution mode for the command, a limit of one with 0 and 2 closed | `s5/fail-prlimit.sh`, `s5/fail-inner.sh`, `s5/fail-trace.sh`, `s5/opath-exec.c`, `s5b/fail-prlimit.sh`, `s8b/secure-vertex.sh`, `w4/fail/fail-prlimit.sh`, `w4/secure/secure-vertex.sh` (s8b's, unchanged), `w4/lim1b/lim1b-inner.sh` | `s5/s5-prlimit.txt`, `s5/tr-*.txt`, `s5b/s5b-failures.txt`, `s5b/tr-*.txt`, `s8b/s8-secure-vertex.txt`, `w4/fail/fail.txt`, `w4/secure/secure.txt`, `w4/lim1b/lim1b.txt`; void and kept: `s5/s5-failures.txt` (dash's `ulimit`), `s8/` (a stray argument), `w4/lim1/` (its rows without `/dev`; `VOID-absent.txt` says why) |
| E30 | `socket` refused with `ENFILE` by a preloaded library, with `/dev` in place and empty | `w4/probe/shim.c`, `w4/probe/refuse-inner.sh` | `w4/probe/run.txt`, `w4/probe/dev-*`, `w4/probe/nodev-*` |
| E31 | the constructor's body under a counting allocator, debug and release, nothing closed and 0 and 1 closed; a panic inside such a constructor | `w4/probe/ctor.rs` | `w4/probe/build.txt`, `w4/probe/run.txt`, `w4/probe/pp-ctor-*.err` |
| E32 | `LD_DEBUG_OUTPUT` with closed descriptors, for base, P3 and P3R | `w4/lddebug/p4-lddebug.sh` (the reviewer agent of `66bad55`'s, unchanged), run with `sh` | `w4/lddebug/lddebug.txt`, `w4/lddebug/run2-*`; void and kept: `lddebug-void-not-executable.txt` |
| E33 | `/proc` an empty `tmpfs`, and `/proc/self/fdinfo` hidden, for base, P3 and P3R | `w4/noproc/noproc-inner.sh` | `w4/noproc/noproc.txt`, `w4/noproc/noproc-*`, `w4/noproc/nofdinfo-*` |
| E34 | the test of the sources on each candidate; clippy `-D warnings`, `cargo fmt --check`, rustdoc `-D warnings` and the tests of `vertex-cli` and `vertex-xfsz` with `--no-fail-fast`; `Cargo.lock` and `Cargo.toml` unchanged after `--locked` builds; the dynamic symbols and `.init_array` | (inline, `orchestration/capped cargo …` in `try-069/wt/` with the patch applied) | `s2/s2-sources-test-*.txt`, `s2/s2-clippy-tests-p2*.txt`, `s2/s2-tests-nofailfast-p2s.txt`, `w4/p3-build-and-sources-test.txt`, `w4/p3r-clippy-tests.txt`, `w4/p3r-fmt-doc.txt`, `w4/dynamic-symbols.txt` |
| E35 | start-up time, 1000 runs per binary per round, interleaved; the system calls added | `s7/timing.c` | `s7/s7-timing.txt`, `s7/s7-timing-safe.txt`, `s7/s7-syscalls.txt`, `s7/sc-*.txt`; void and kept: `s7/s7-timing-void-unsplit.txt` |
| E36 | std's documentation searched for code before `main`: E10's render, and a new render of `thread`, `panic`, `alloc`, `os::unix::net`, `sync`, `os::fd`, `env` | `w4/stddoc/lib.rs` (rustdoc 1.100.1 from the installed metadata) | `w4/std-docs-before-main.txt`, `-2.txt`, `-3.txt`, `w4/stddoc/render.txt`, `w4/stddoc/doc/` |
| E37 | a parent's socket, without close-on-exec, on 0, 1 or 2, under base, P1 and P2b | `s6/neg.sh`, `s6/sock-exec.c` | `s6/s6-p2b-negative.txt`, `s6/run-*` |
| E13 again | W2's text and the header applied to a copy of the specification at `40e4b18`, and compared with the worktree's | `VERTEX_SECONDS=100 timeout 120 orchestration/capped sh w4/e13/e13-apply-r7.sh <name>`, which runs `w4/e13/apply-r7.py` with `/usr/bin/python3.14 -I` | `w4/e13/e13-apply-r7-draft1.txt` on a draft, `w4/e13/e13-apply-r7-final.txt` at the first commit of this step, `ff409fc`, and `w4/e13/e13-apply-r7-final2.txt` on the files as committed at the head, each with its copy of the record in `w4/e13/run-r7-<name>/`: one quoted paragraph, twelve phrases once each, five phrases absent, the header texts and the anchor once each, 27 rows unchanged, changes only at lines 4 and 5 and one insertion after line 399, `cmp` exit 0 |

**`orchestration/checks.sh`.** Run in the worktree as `orchestration/checks.sh > <log> 2>&1; echo "exit $?"`, with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`. The log at the head is kept as `try-069/w4/checks-<SHA>.log`, and the report to the coordinator gives its pass, FAIL and revision lines.

**The earlier steps' evidence**, E1 to E24, is in `/tmp/claude-1000/s/949422902579/scratchpad/try-026/` (E1 to E23) and `try-026b/` (E24), read only in this step; the handoff of the second step, in this file's history at `5d5106a`, names each script and output.

## Skipped tests and why
- **No test of the command.** The board's acceptance puts the acceptance, with its specification text, before any code, tests included. The tests of the fix come in the implementing step, after pull request #75 merges (ADR-0012, W4, "The evidence"; "Follow-up" 5).
- **Not run on the fix:** E24's `build bad.vtx -o l2` and `build missing.vtx -o l2`; a file bound over `/dev/null`; a real `ENFILE` or a policy that refuses Unix sockets; a library preloaded that opens a file on a closed descriptor; a limit of one with standard error alone closed; the timing of P3 and P3R; a non-blocking socket.
- **Secure-execution mode** was run only with a file capability; nothing set-user-ID, set-group-ID or under a security module. `check /dev/stdin` in that mode was not run.
- **Whether CI's runners allow `unshare -r -m`** was not checked; the implementing step finds out from its first CI run (W4, "The evidence").
- **A failure of code generation with an output path that names descriptor 2**, binfmt_misc's open-binary flag, any C library but glibc, a compiler without the Rust runtime, and anything as root were not run, as before.

## Correctness/security review notes
- **Everything built or run went through `orchestration/capped`,** with `timeout`; `orchestration/checks.sh` caps itself. Nothing ran as root; `unshare -r -m` maps the user to root inside a namespace only.
- **Read-only `gh` only**, with `--json`. Nothing was posted, pushed or merged.
- **Nothing was deleted.** Void runs are kept beside the runs that replaced them, with a note where the reason is not in the output.
- **Scratch programs that edited the record and this file** replaced exact phrases after checking that each occurs once (`python3.14 -I` with an assertion per phrase), or spliced sections written in `try-069/w4/edit/` between two checked lines. The specification was changed with an editor, and checked against the record's text by E13.
- **The fix's `unsafe`** is one attribute on a static; its body is safe and uses the standard library. The safety argument and what it rests on that is observed rather than promised are in W4, "The safety argument".

## Known limitations and outstanding questions
- **The command does not do what W2's text says where `/dev/null` cannot be opened** until the fix merges and is verified (the paragraph at the head of this file). Issue #69 stays open.
- **What is not fixed by W4** (W4, "What is not fixed"): secure-execution mode without `/dev/full` or `/dev/null`, ended by SIGSEGV in the loader, a departure with standard error alone closed that no change of the command reaches, for the coordinator to put to the owner; `O_PATH` from the parent where `/dev/null` cannot be opened (SIGABRT); a refused socket (as today); limits on open files (SIGABRT for what stays closed, or the loader's 127); no `/proc` (safe); no `/proc/self/fdinfo` (P3's outcomes, allowed).
- **W2's case stays open between outcomes**; the fixed command's choice is pinned by its own tests, not by the text.
- **W2's clause allows a file the C library or the operating system opens on a closed descriptor before any of the compiler's own code runs, in any start**, the loader's log under `LD_DEBUG_OUTPUT` included (E32), and any file opened by code the environment puts into the process. glibc on this host leaves nothing there in an ordinary start unless the environment asks it to; no other C library was looked at, and for the operating system there is the binfmt_misc lead, not run.
- **The order of the constructor and the runtime's check** is observed (E28) and not documented (E10, E36).
- **Paths outside VTX-026's set** that the fix makes false: the root `Cargo.toml`'s two comments, ADR-0011's pointer, and three sentences under `.claude/` (W4, "Every path"). Whether any of the `.claude/` files is a governance file under `CLAUDE.md`'s rule 4 I did not establish.
- **Not established** (ADR-0012 lists them): nothing as root; only a file capability of the starts in secure-execution mode; only glibc; binfmt_misc; a failure of code generation with `-o l2`; no compiler without the runtime; the fix only as patches outside the repository; std's behaviour before `main` observed, not read; CI's namespaces; whether the statuses reach a compiler ended by a signal, left open by choice; a FIFO at `/dev/null`; the runtime's source; POSIX's text; bash's report of SIGABRT; any system but Linux 7.0.0-43, x86-64, glibc 2.43.
- **Silences of the accepted text found beyond the task's question** (unchanged): when a path's meaning is fixed, beyond C8's and C9's "when it looks just before the rename"; C12 does not name files or descriptors, which the loader's 127 under a limit falls in; what a compiler does with a source that blocks when read; section 6.3 names Rust in normative text ("a Rust panic"); whether `check /dev/stdout`, with standard output a pipe the compiler itself would write, could block.

## Review findings and resolution
Pull requests #67 and #71: every report was answered by the revision after it; ADR-0012's "Review" says how, finding by finding.

At `66bad55`, pull request #71: the Claude specification guardian agent found it ROUTINE, and the Claude reviewer agent approved it with nonblocking suggestions, R1 and R2. Same-vendor agent reviews, not independent ones. The coordinator merged it as `5d5106a` and listed in issue #70 what was owed. Each item, and what this revision does:
- **R1, two sentences false under `LD_DEBUG_OUTPUT`:** run as E32. "Choosing the clause" says glibc leaves nothing on a closed descriptor in an ordinary start unless the environment asks it to; W1's first item takes "unless a file is already open there", a correction about the command and not the reading; and the twin of this file (its line 138 at `5d5106a`) is gone, its point under "Known limitations" rewritten.
- **W2's clause:** "of its own accord" dropped with the reason; `LD_PRELOAD` and code the environment injects named; "its dynamic loader included"; the gap at C13 closed in its strongest form (decisions 6 and 7).
- **How the owner's answers are told:** "Decision authority" and W3 now say that the answer on W2's record settles this record's answers only, that the owner decided v0.1 is not released with the defect, and that VTX-026 carrying the fix is the coordinator's choice, not the owner's words; W4 is of the first row on two counts, and a launcher would have been of the second.
- **Line 34:** "is to carry", with the board quoted as it reads since pull request #73.
- **The limitation statement:** today's no longer says "of v0.1", and a second describes the fixed command.
- **The board:** the coordinator's, done in pull request #73. Pull request #73's S1: W4, "Every path". S3: the board's sentences, the coordinator's; not changed here.

Errors of measurement caught while preparing this revision are listed in ADR-0012's "Review", with the void outputs kept.

This revision: no agent had reviewed it when it was written; the reports on it are comments on pull request #75.

## Next ready tasks and blockers
1. Pull request #75: a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of its exact head, and the owner told, who may overrule W2 or W4. They are accepted when it merges.
2. The paths outside VTX-026's set (W4, "Every path"), by a reviewed change to the board or pull requests of their own, before the code that makes them false merges: the coordinator's.
3. After pull request #75 merges: the code, tests first, each test shown to fail on today's command: the gate test without a namespace, the namespace test, the amended test of the sources; then the matrix and the runs W4 lists on the command as built.
4. Issue #69 closed by the coordinator only after the fix merges and is verified. VTX-011 then carries the limitation statement for the fixed command into the evidence for the release gate.

## Owner approval if applicable
The owner answered, in the coordinator's session on 2026-12-10, as the coordinator reports on issue #69: an ADR with the first row's procedure is enough for this record's first-row answers, and v0.1 is not released with the defect of issue #69, with the design left open. W2 and W4 are of the first row: the owner is told when pull request #75 is reviewed, and may overrule either. Nothing in this step is the owner's approval, and none is claimed.

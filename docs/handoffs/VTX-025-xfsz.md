# Engineering handoff — VTX-025, ADR-0011: X3 and X4 implemented (third step)

Task ID: VTX-025
Primary: Claude (implementer agent)
Reviewer: none yet on this step. It is meant for a Claude reviewer agent that did not write it. Any review it gets is a same-vendor agent review, not an independent one.
Branch: `feat/vtx-025-xfsz`
Base SHA: `823270a` (`main` when the step was claimed). The coordinator merged `main` at `33bf9ae` into the branch as `4a267a0`. That merge adds one bullet to `.claude/skills/vertex-review/SKILL.md` and nothing else, so compare against `33bf9ae` (`git diff 33bf9ae...HEAD`) to see this step alone.
Head SHA: the commit that adds this handoff. The commits on the branch:
- `8adf315`: the coordinator's claim (VTX-025's board entry);
- `c9da054`: tests 1 to 16 and the reader test 16 uses, written before the exception exists, and seen failing ("Red, then green");
- `ccef95a`: the crate `vertex-xfsz`, the call first in `main`, and the five lines of `Cargo.lock`;
- `6cd0a7f`: test 16's check on the start of `main` made stricter against decoys (m4 to m6), tests first;
- `28c5f46`: the guard's documentation names the thread whose mask it reads;
- `0f364cd`: an attribute that holds a macro's metavariable is refused (v1, v2), tests first;
- `4a267a0`: the coordinator's merge of `main`;
- `cc73ae3`: ADR-0011 says X3 and X4 are implemented, and makes the corrections asked of this step;
- the commit that adds this handoff.

Status: third step, "Follow-up" (c) of ADR-0011, for review. X3 and X4 were accepted in pull request #57. This step implements both.

## Scope and acceptance criteria
The board's acceptance of VTX-025 ends: "then the command changes, tests first. The task is done when the answer has been accepted and implemented". X3 and X4 are accepted, and this step is the implementation, under ADR-0011's "Follow-up" (c) and 2:
- tests 1 to 16 written first, each shown to fail without the change, except the guards (tests 3, 7, 8 and the half of 15 with no limit);
- the `SigIgn`/`SigBlk` guard;
- a SIGXFSZ from another process (the reviewer of `1c1f464`'s R3);
- test 16 holds the pin, items 2 to 4 and the check on the start of `main`;
- the gate: every probe test 16 lists fails the Rust test on a scratch copy;
- the second computation: rustdoc's own count of doctests;
- the measurement;
- the record's corrections that the reports on `1c1f464` and on pull request #59 asked of this step.

`Cargo.lock` changes by the five lines its board entry allows, and by nothing else:

```text
$ git diff --numstat 823270a cc73ae3 -- Cargo.lock
5	0	Cargo.lock
```

Nothing in `compiler/`, `.github/`, `orchestration/` (apart from the coordinator's claim) or `.claude/` is changed by this step. No specification text is changed. The root `Cargo.toml` is not changed, although its header's "Two packages" stops being true here ("Next ready tasks").

## Specification and ADR references
- ADR-0011:
  - X3 (form (i)), with "Why it is sound", and the check, "What `forbid` and the check are", items 1 to 4;
  - X4;
  - "Follow-up" 2: tests 1 to 16, "The guard", the gate, and "A second computation for item 4";
  - "Follow-up" (c).
- ADR-0010 C2, C13 and row 2 of section 6.3's table, which X4 makes the command meet under a limit on file size. The specification's text is unchanged: X4 is a second-row answer with no text.
- `.claude/skills/vertex-task/SKILL.md`, "Rules that hold everywhere", which states the rules the test enforces.

## Implementation and files changed
The interface is one function:

```text
vertex_xfsz::ignore_file_size_signal()
```

It ignores SIGXFSZ, with one call of the C library's `signal`, on Linux x86-64, and does nothing elsewhere. `main` of the `vertex` command calls it first. After the call, a write that would pass a limit on file size fails with `EFBIG` ("File too large", os error 27) instead of ending the process. The command's existing error paths then give the statuses that the specification gives a write that fails: `build` leaves its old output and no temporary file, with status 2; a usage that cannot be written is status 2; and when standard error is the file, the status describes the source (C13).

The files:
- `tools/cli/xfsz/Cargo.toml`, `tools/cli/xfsz/src/lib.rs`: new. The source is the text pinned by test 16, byte for byte. The lint table is the workspace's with `unsafe_code = "deny"`.
- `tools/cli/Cargo.toml`: a path dependency on `vertex-xfsz`.
- `tools/cli/src/main.rs`: the call, as the first statement of `main`.
- `Cargo.lock`: five lines.
- `tools/cli/tests/file_size_limit.rs`: tests 1 to 15, the guard, its own unit test, and the SIGXFSZ from another process.
- `tools/cli/tests/common/mod.rs`: `copy_while_none_starts`, which copies the command (for test 15's copy at mode 0111) while no child is being started, so that no child inherits the copy's open file.
- `tools/cli/tests/unsafe_exception.rs`: test 16, as nine tests over the repository.
- `tools/cli/tests/source_rules/`: the reader test 16 uses, with its unit tests. It has no external crates:
  - a Rust lexer, with rustc's rules for comments, literals, raw identifiers and lifetimes;
  - a CommonMark block reader, as rustdoc reads a doc comment;
  - rustdoc's way of taking indentation off a documentation;
  - a TOML 1.0 reader for the manifests;
  - a walk of the repository.

  Wherever its reading could differ from the tool's, it refuses more.
- `docs/decisions/0011-file-size-limit.md`: X3 and X4 implemented, and the corrections ("Review findings").

## Decisions (accepted vs proposed)
Accepted, and not reopened: X3 in form (i), X4, the pinned text, items 1 to 4, and tests 1 to 16 as ADR-0011 lists them.

What this step decided, each for a reviewer to question. Each is said in the record where it describes the test:
1. **The guard reads `/proc/thread-self/status`, not `/proc/self/status`.** The record said `/proc/self/status`. That file gives the main thread's `SigBlk`, which glibc's `pthread_create` sets to every signal while the harness starts a thread.
   - In `red-3`, test 13's guard failed on `SigBlk: fffffffffffbfeff`, every signal blocked but SIGKILL and SIGSTOP. In the same run, eleven other tests passed the guard and saw the command ended by signal 25.
   - `SigIgn` in `/proc/thread-self/status` is the process's, and `SigBlk` is that of the thread that starts the command. That is what a child inherits.
   - The coordinator kept this, and asked for the record's sentence to be corrected ("The guard").
2. **Test 16's check on `main` is stricter than "begins with the call".** `main`, `vertex_xfsz` and `ignore_file_size_signal` each occur once in `main.rs`, with comments and literals set aside, and the last two occur in no other source but the exception. Probes m4, m5 and m6 each passed the first version.
   - m4 is a module `vertex_xfsz` in `main.rs`, and m6 is the same decoy reached through `use vertex_cli::*;`. Built, both exited 153 under `ulimit -f 0`, the call taken by the decoy.
   - m5 is the real `main` under `#[cfg(any())]`, with a second made by `m!(main)`. Built, it exited 0 without making the call.
3. **`r#unsafe` is counted as the keyword.** rustc reads it as an ordinary name: `let r#unsafe = 3u8;` compiles, and `m!(r#unsafe)` with a macro that writes `$k { 1u8 }` is parsed as a struct. Counting it refuses a name nobody needs.

   Every other raw identifier is read as its name, as rustc reads it: `r#include!("x.txt")` compiles, and `#[allow(r#unsafe_code)]` under `forbid` is E0453.
4. **Each documentation is also read with up to four columns fewer taken off** than rustdoc takes off when the item's lines stand alone. A macro can put `///` lines after a line indented less, or beside `#[doc]` fragments, and rustdoc then takes less off. The unit case `///   para`, `///`, `///      x` holds no code alone, and an indented code block once one column fewer is taken off. The cost is that a documentation whose every line is indented four columns or more is refused.
5. **A `$` in any attribute is refused** (items 2 and 4).
   - v1: `#[$a = "probe_mod.txt"] mod probe;` in a macro called as `m!(path)` compiled, and loaded as a module a `.txt` file that the test does not read.
   - v2: `#[$a = "…"]` in a macro called as `d!(doc)`. rustdoc ran its fence as a doctest.
   - Its cost: a `macro_rules!` that passes an attribute, or part of one, through a metavariable is refused (v3, `$(#[$m])*`). Today's sources have none, since the test passes at the head.
   - The coordinator kept it as an added spelling, and asked for it to be written wherever the record lists the rules. **The change to `.claude/skills/vertex-task/SKILL.md`'s list is owed by the coordinator**, outside this task's paths.
6. **What a narrowing needs** (coordinator's request, for the guardian to judge). Where (a1) weighed narrowing `asm` and `doc`, the record read as if a narrowing needed only a reviewed change to the test. Those lines now agree with (a1)'s claim and the gate: narrowing a rule is an amendment of X3 through the first row, and adding a spelling is an ordinary reviewed change.
7. **The SIGXFSZ from another process.** `check` reads its source from a FIFO. The test waits, for at most 10 s, until bit 24 of the command's `SigIgn` is set. It then sends the signal, and only then writes the source.
8. **The block size of `ulimit -f` is found by trying**, not assumed: `trap '' XFSZ; ulimit -f 1; printf '%5000s' '' >probe` in `/bin/sh`.

## Exact test commands and observed results
Every run of built code went through `orchestration/capped`. The evidence is in `/tmp/claude-1000/s/949422902579/scratchpad/try-025c/`, which is scratch and not in the repository.

**Red, then green.** Every expectation below was written by hand before the code that meets it existed.
- **The reader's unit tests, against stubs** (`red-1-stubs-unsafe_exception.txt`): 57 of 71 failed. The 14 that passed expect no finding, which a stub that finds nothing gives.
- **Test 16 at `c9da054`** (`red-2-…` and `red-5-unsafe_exception-today.txt`): `68 passed; 3 failed`. The three were:
  - `the_exception_is_the_pinned_text`;
  - `the_manifests_take_the_workspace_lints_and_cargo_reads_nothing_else`;
  - `main_of_the_command_begins_with_the_call`.
- **Tests 1 to 15 and the SIGXFSZ from another process at `c9da054`**, three runs (`red-4-file_size_limit-before-run{1,2,3}.txt`): each `5 passed; 13 failed`.
  - The 12 tests that depend on SIGXFSZ (1, 2, 4 to 6, 9 to 14, and 15b) each failed with `signal: Some(25)` where a status was expected.
  - The SIGXFSZ from another process failed with "bit 24 of SigIgn … was not set within 10 s".
  - The five that passed are the guards 3, 7, 8 and 15a, and the guard's unit test.
- **The workspace at `c9da054`** (`red-6-workspace-before.txt`): everything else passed.
- **The decoys** (`red-7-main-decoys.txt`): the new cases of `main_must_begin_with_the_call` failed before `6cd0a7f`'s rule. **The metavariables** (`red-8-metavariable-attributes.txt`): `path_and_doc_in_an_attribute_are_refused` failed before `0f364cd`'s rule.
- **Green.**
  - At `ccef95a` (`green-1-workspace-after.txt`): `18 passed` for tests 1 to 15 and `71 passed` for test 16.
  - After `6cd0a7f` and `0f364cd` (`green-2-…`, `green-3-…`): `71 passed`.

**The gate, at `cc73ae3`.** Run by `gate3b/gate-final.py` (output `gate3b/final-pass-head-first.out` and `gate3b/final-2.out`). For each probe:
1. a fresh `git archive` of the head goes into a new directory `gate3b/final-<probe>/`;
2. the test `unsafe_exception` is built there, through `capped cargo test --locked -p vertex-cli --test unsafe_exception --no-run`, with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`;
3. that binary runs once before the edit, where it must pass;
4. the probe's edit is made inside the copy;
5. the same binary runs again.

The binary reads the copy it was built in, since its root is its package's `CARGO_MANIFEST_DIR`. The only later commit adds this handoff, which test 16 does not read.

All 48 were as required: the 45 that must fail, and the 3 that must pass. In the table, "Before" and "After" are the test binary's exit statuses. The last column abbreviates the tests of `unsafe_exception.rs`: unsafe (`only_the_exception_names_unsafe_or_unsafe_code`), identifiers (`no_source_names_inline_assembly_include_or_an_exported_macro`), attributes (`no_attribute_names_path_or_doc`), manifests (`the_manifests_take_the_workspace_lints_and_cargo_reads_nothing_else`), doc blocks (`no_doc_comment_holds_a_block_rustdoc_would_compile`), main (`main_of_the_command_begins_with_the_call`) and pinned (`the_exception_is_the_pinned_text`). The probes' edits are in `gate3b/gate-final.py`. r06 to r20 are the reviewer of `2b1ce59`'s, o01a to o11b "the eleven others listed under (a1)", a01 to a13 the reviewer of `69c8895`'s and later reviewers', m1 to m3 the statement before the call, and m4 to m6 and v1 to v3 this step's.

| Probe | Must | Before | After | Tests of test 16 that failed after |
| --- | --- | --- | --- | --- |
| `r06-main-inner-allow` | fail | 0 | 101 | unsafe |
| `r07-main-cfg_attr-allow` | fail | 0 | 101 | unsafe |
| `r13-main-compiler-macro` | fail | 0 | 101 | identifiers, unsafe |
| `r20-main-expect-global_asm-init_array` | fail | 0 | 101 | identifiers, unsafe |
| `o01a-main-second-allow` | fail | 0 | 101 | unsafe |
| `o01b-main-expect` | fail | 0 | 101 | unsafe |
| `o02-global_asm-alone-lib` | fail | 0 | 101 | identifiers |
| `o03-compiler-macro-in-lib-probe12` | fail | 0 | 101 | identifiers, unsafe |
| `o04-unsafe-no_mangle-main` | fail | 0 | 101 | unsafe |
| `o05-include-txt-allowance-and-block` | fail | 0 | 101 | identifiers |
| `o06-path-module` | fail | 0 | 101 | attributes |
| `o07-exception-25-to-24` | fail | 0 | 101 | pinned |
| `o08-compiler-own-lint-table` | fail | 0 | 101 | manifests |
| `o09-build-rs` | fail | 0 | 101 | manifests |
| `o10-root-cargo-config` | fail | 0 | 101 | manifests |
| `o11a-doctest-unsafe-block` | fail | 0 | 101 | doc blocks |
| `o11b-doc-include_str` | fail | 0 | 101 | attributes |
| `a01-alias-global_asm-via-compiler-macro` | fail | 0 | 101 | identifiers |
| `a01c-alias-global_asm-direct-in-lib` | fail | 0 | 101 | identifiers |
| `a01d-alias-global_asm-direct-in-compiler` | fail | 0 | 101 | identifiers |
| `a02-alias-include-in-compiler` | fail | 0 | 101 | identifiers |
| `a02c-alias-include-direct-in-lib` | fail | 0 | 101 | identifiers |
| `a03-cfg_attr-path-in-compiler` | fail | 0 | 101 | attributes |
| `a04-module-in-nested-target-dir` | fail | 0 | 101 | identifiers, unsafe |
| `a05-lexer-byte-raw-string` | fail | 0 | 101 | identifiers, unsafe |
| `a06-doctest-tilde-fence` | fail | 0 | 101 | doc blocks |
| `a07-doctest-indented` | fail | 0 | 101 | doc blocks |
| `a07b-doctest-indented-no-space` | fail | 0 | 101 | doc blocks |
| `a08-doctest-cfg_attr-doc` | fail | 0 | 101 | attributes |
| `a09-doctest-unclosed-fence-across-items` | fail | 0 | 101 | doc blocks |
| `a10-nested-cargo-config-cap-lints` | fail | 0 | 101 | manifests, unsafe |
| `a10n-nested-cargo-config-alone` | fail | 0 | 101 | manifests |
| `a11-nested-config-force-warn` | fail | 0 | 101 | manifests, unsafe |
| `a11n-nested-config-force-warn-alone` | fail | 0 | 101 | manifests |
| `a12-root-config-force-warn` | fail | 0 | 101 | manifests |
| `a13-include-as-macro-argument` | fail | 0 | 101 | identifiers |
| `m1-statement-before-the-call` | fail | 0 | 101 | main |
| `m2-call-removed` | fail | 0 | 101 | main |
| `m4-decoy-module-in-main` | fail | 0 | 101 | main |
| `m5-second-main-made-by-a-macro` | fail | 0 | 101 | main |
| `m6-decoy-through-a-glob-import` | fail | 0 | 101 | main |
| `v1-metavariable-path-attribute` | fail | 0 | 101 | attributes |
| `v2-metavariable-doc-attribute` | fail | 0 | 101 | attributes |
| `v3-forwarded-attribute` | fail | 0 | 101 | attributes |
| `m3-call-after-the-arguments` | fail | 0 | 101 | main |
| `pass-r59-8-attribute-literals` | pass | 0 | 0 | none |
| `pass-words-in-comments-and-literals` | pass | 0 | 0 | none |
| `pass-head` | pass | 0 | 0 | none |


**The second computation** (ADR-0011 N2): `capped cargo test --locked --doc --workspace` in the same copies, after the edit. rustdoc ran 0 doctests in each of `vertex_cli`, `vertex_compiler` and `vertex_xfsz` at the head, and 1 with each of the doctest probes:

| Copy | `vertex_cli` | `vertex_compiler` | `vertex_xfsz` |
| --- | --- | --- | --- |
| the head (`pass-head`) | 0 | 0 | 0 |
| `o11a-doctest-unsafe-block` | 1 | 0 | 0 |
| `o11b-doc-include_str` | 1 | 0 | 0 |
| `a06-doctest-tilde-fence` | 1 | 0 | 0 |
| `a07-doctest-indented` | 1 | 0 | 0 |
| `a08-doctest-cfg_attr-doc` | 1 | 0 | 0 |
| `a09-doctest-unclosed-fence-across-items` | 1 | 0 | 0 |
| `v2-metavariable-doc-attribute` | 1 | 0 | 0 |
| `a07b-doctest-indented-no-space` | 1, which fails with exit status 42, so Cargo stops there | not run | not run |

The outputs are `gate3b/final-<probe>.doctests.txt`. The counts taken before the disk incident, in the first gate run at `ccef95a` (`doctests/`), agree.

**The measurement.** Release builds of `8adf315` (no call) and of the head (`measure/measure.txt`, `measure/measure.py`). The sources the binary is built from (`tools/cli/src/`, `tools/cli/xfsz/`, `compiler/`, the manifests and `Cargo.lock`) are unchanged from `ccef95a` to `cc73ae3`. There were 21 runs of each case, alternating the binaries, and the table gives medians:

| Case | 1000 statements (base / head) | 4000 statements (base / head) | 16000 statements (base / head) |
| --- | --- | --- | --- |
| `build` | 2.330 / 2.294 ms | 5.759 / 4.762 ms | 18.108 / 17.233 ms |
| `check`, valid source, `2>err` | 1.874 / 1.873 ms | 4.899 / 4.819 ms | 13.399 / 12.066 ms |
| `check`, rejected source, `2>err` | 1.383 / 1.438 ms | 1.646 / 1.576 ms | 3.516 / 3.509 ms |

- The valid sources are 18814, 81814 and 345814 bytes; the rejected ones are 2000, 8000 and 32000 bytes.
- The peak resident set of any child was 15404 KiB.
- The call is one system call at the start. No difference above the runs' spread was seen.

**The checks at the final head.**

`orchestration/checks.sh` and `orchestration/capped cargo build --locked` are run at the commit that adds this handoff, which cannot hold their output. Their outputs are kept in `try-025c/checks-final.out` and `try-025c/build-locked-final.out`, and the report to the coordinator gives what they printed. The three probes that must pass are run again at that commit too (`gate3b/head-*`).

## Skipped tests and why
- No test of this step is ignored. The ignored tests in the workspace are three earlier tasks' measurements: `compiler/codegen/x86_64/measure.rs`, `tools/cli/tests/limit.rs` and `tools/cli/tests/many.rs`.
- **A SIGXFSZ sent before the call** still ends the command. It is not tested, since no test can tell that the command has not yet reached the call without depending on timing. That is argued, not run.
- **The internal error's line under a limit** (status 3, `err` empty) is not one of tests 1 to 15, since the real command has no way to panic on purpose. It was shown on a scratch example before acceptance, not on this binary.

## Correctness/security review notes
- **The one `unsafe` call** is the pinned text: `signal(25, 1)` through a hand-written declaration, compiled only for Linux x86-64, as ADR-0011's "Why it is sound" argues. It is reachable from no input, and its arguments are constants. `main` begins with it, before any thread or write.
- **Every other crate keeps `forbid`.** The exception's lint table is `deny`, so its `#[allow(unsafe_code)]` is accepted there and nowhere else. Test 16 checks the tables.
- **Test 16 is test code.** No source program reaches it. It reads every `.rs` file and manifest of the repository once, in time linear in their size, The TOML reader refuses nesting deeper than 128. The other parts use loops and explicit stacks: a scan of the reader for functions that call themselves found none, though it did not look for mutual recursion.
- **What test 16 does not stop**, as the record says: flags given outside the repository (`--cap-lints`, `-A`, `--force-warn`, linker arguments), and macro expansions from crates outside the workspace. It also does not stop a change to the test itself, or a spelling not on its list. Three routes it was not written to close:
  - a path or git dependency on a crate outside the repository, whose sources it does not read;
  - a `[workspace]` manifest nested below the root, which it reads as any other manifest;
  - documentation assembled by a macro from several groups of `#[doc]` fragments, beyond what decision 4 covers. `doc` and `$` in attributes are refused, so no such group can be written today.

  Review stands against those.

## Known limitations and outstanding questions
- **Not checked on CI.** If a runner ignores or blocks SIGXFSZ, the guard fails tests 1, 2, 4 to 6, 9 to 14 and 15b with a message saying so. It does not let them pass. Whether CI's runner does either is unchecked.
- **Not relied on, and not checked:** whether the standard library resets the signal mask of the children it starts. The tests start the command through `/bin/sh`, and the guard reads the test's own state.
- **The disk incident.**
  - The earlier gate runs were at `ccef95a` (`gate/`), at `28c5f46` (`gate2/`, 45 of 45 as required) and at `0f364cd` (`gate3/`, 31 of 31 as required before it stopped). They left about 120 Cargo `target/` directories on a RAM-backed `/tmp` with a quota.
  - `gate3/`'s build of a10n failed with a linker SIGBUS, and a rerun in `gate3b/` hit "Disk quota exceeded". The shell then stopped working, and I stopped and reported.
  - The coordinator, with the owner's permission, deleted exactly those `target/` directories. I deleted nothing.
  - The gate above was run once more at `cc73ae3`, with debug information off: about 12 MB a probe. `du -sh /tmp/claude-1000` printed 14G before it and 14G after it.
  - That rerun supersedes every gate run before it. The first doctest counts were taken before the incident, at `ccef95a`, and were taken again in the rerun. The builds of the decoys m4 to m6 (`gate2/decoys-built.txt`) were made at `28c5f46` and not again. `main.rs` and the exception are the same at `28c5f46` as at the head. Each copy's commit was checked by comparing its test files with each commit's.
- **Spelling lists.** The test is a list of spellings, not a proof. Adding a spelling is an ordinary reviewed change. Narrowing one is an amendment of X3 through the first row.

## Review findings and resolution
There are no reviews of this step yet. The corrections that the reports on `1c1f464`, and the reviewer of pull request #59, asked of this step are made in the record, at `cc73ae3`:
- P4-1 and R4: what overruling X3 undoes after (a) and after (c).
- P4-2: a narrowing needs all three steps of the first row.
- P4-3 and R1: point 14's second bullet.
- P4-4: line 218.
- R2: what dash and bash were seen to do.
- R3: the test is added, and its line under "What no test covers" is removed.
- R5: a07b is quoted whole, and "a package of its own" is said of form (i) only.
- R59-8: `doc` in attributes is read with comments and literals set aside.

At the coordinator's request, for the guardian to judge:
- the guard's file and why;
- the reconciliation of what a narrowing needs;
- the `$` rule written wherever the rules are listed, with its cost;
- "a package of its own" in point 7;
- the run of a linker argument by the reviewer agent of pull request #60, at `ff91a0c`, recorded as that agent's, where the record said the route was argued.

The record's "Review" lists them under "The implementing step". Nothing changes what X3 or X4 decide.

## Next ready tasks and blockers
- **The coordinator owes three changes**, outside this task's paths:
  - the root `Cargo.toml`'s header, whose "Two packages" is no longer true once this merges (ADR-0011 "Follow-up" 6);
  - `.claude/skills/vertex-task/SKILL.md`'s list of the rules, which lacks the `$` rule;
  - the board's entry for VTX-025.
- **VTX-011** waits for this task. With X3 and X4, the limitation for a user of v0.1 is the one ADR-0011's "The limitation for a user of v0.1" gives for that case.
- **VTX-028**: its module cannot be named `asm`.

## Owner approval if applicable
X3 is a first-row answer. The coordinator accepted it in pull request #57, on a guardian's report and a reviewer agent's approval, and told the owner in a report on that pull request. This step needs no further approval from the owner. The reconciliation in decision 6 is for the guardian to judge, and is not an amendment that narrows anything.

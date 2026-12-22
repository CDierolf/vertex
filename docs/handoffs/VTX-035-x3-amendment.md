# Engineering handoff

Task ID: VTX-035, its first step: the amendment of ADR-0011 X3, as ADR-0017
Primary: Claude (implementer agent)
Reviewer: none yet
Branch: `docs/VTX-035-x3-amendment`
Base SHA: `b1644a4` (`main`); `main` at `9559c12` (#118) is merged in at `58186a9`
Head SHA: the branch's head, which the report to the coordinator names
Status: ADR-0017's U1 is put forward for acceptance, with the texts that its acceptance applies. Nothing is implemented, and nothing is pushed.

## Scope and acceptance criteria
The record that ADR-0015's condition 3 and question 4 ask for, before any code: an explicit, narrow exception in X3 for the entry's `global_asm!`, the entry's safety argument, and every sentence of ADR-0011 that the exception makes false. One pull request proposes and accepts it, separate from the implementation, and applies what the acceptance applies.

## Specification and ADR references
- ADR-0011 X3 and ADR-0012 W4, at `b1644a4`.
- ADR-0015 as pull request #118 accepted it, at `9559c12`.
- For the safety argument, since the second round: the x86-64 psABI's `low-level-sys-info.tex` (master, 2026-12-22) and Linux v7.0's `fs/binfmt_elf.c`, `fs/fcntl.c`, `drivers/char/mem.c` and `arch/x86/include/asm/elf.h`. The coordinator fetched them. They are in `VTX-035/sources` of the evidence folder, which is not in the repository, with their SHA-256.
- No specification text changes.

## Implementation and files changed
- `docs/decisions/0017-secure-execution-entry.md`, new.
- `docs/decisions/0011-file-size-limit.md`: one item, line 734, under X3's "Amended since acceptance", in the form of pull request #66's. No other line changes.
- `docs/decisions/0015-secure-execution-start.md`, six lines, none moved: line 281 (item 2's sentence), the lists of the delegated decisions (lines 2, 8 and 343), the source of the two duties for nb (line 365), and the date line, which says so.
- `orchestration/tasks/board.json`, VTX-035's object only: `status`, `base_sha`, `branch`, and three sentences of its acceptance. `head_sha` is left for the coordinator.
- `.claude/skills/vertex-task/SKILL.md` (lines 23 and 26), `.claude/skills/vertex-review/SKILL.md` (line 25) and `.claude/agents/vertex-implementer.md` (line 7): the sentences on the `unsafe` exception, as ADR-0017 gives them ("The charter and the harness"). No rule on who reviews, merges or decides changes.
- `Cargo.toml`, the root's: two comments name U1 beside W4. No line but comments changes.
- This handoff, new.

Not changed: the code, the tests, `tools/cli/xfsz/`, or ADR-0012.

## Decisions (accepted vs proposed)
All proposed, in ADR-0017:
- **U1**: one `global_asm!`, in the pinned file only, counted by name. Recommended over a naked function and over an assembly object built by the recipe.
- **The pinned text**, whole, as a diff in the record. Its code is nb's, line for line; only comments differ. In the implementing step a byte that differs is an amendment of U1; after it, any change to the entry's text still is one.
- **The template is string literals only, and no directive in it reads another file**, so that neither `include_str!` nor the assembler's `.include` and `.incbin` move the code out of the pinned file.
- **The entry does not read the result of `fcntl(F_SETFL)`**, by the argument in the record.
- **The manifest of `vertex-xfsz` stays as it is.** The test pins it. Its description does not name the entry, and whether it should is the implementing step's to choose.

## Exact test commands and observed results
`orchestration/checks.sh` on `f93c46b`, which holds every change of the five rounds but this paragraph, one row below and two bold marks in ADR-0017: exit 0, every check passed. Its test runs together: 757 passed, 0 failed, 3 ignored; the test of the sources: 159 passed; doctests: 0 in each of 3 crates. `target` was removed after. The entry is not in that code, so these runs say nothing of it.

The rest reads text:

| Command | Result |
| --- | --- |
| The extraction and `git apply` that ADR-0017 gives, on `tools/cli/xfsz` of `b1644a4` in a scratch directory, then `sha256sum` | `172a5e8f…`, the SHA-256 the record states |
| `VTX-030-entry.patch`, then `VTX-030-entry-nb.patch`, applied to the same file | The first gives `ba5df0a6…`, the evidence folder's `lib-static.rs`. With comments and blank lines left out, the second's 327 lines equal the pinned text's |
| `rustfmt --check --edition 2024` (1.100.1) on the pinned text | exit 0 |
| A script that compares the record's quotations with the lines it cites | 79 compared, ADR-0015's at `9559c12`. One was flagged for a full stop outside the quotation marks; the others match |
| `readelf`, `objdump` and `sha256sum` on `vertex-staticnb-release` | `b13ddf66…`; no `PT_INTERP`; `e_entry` is `vertex_entry`; 92 instructions, nine `syscall` sites |
| Second round: `sha256sum -c SHA256SUMS` on the five sources | all five OK |
| Second round: `diff` of v7.0's `elf.h` and the host's, in `linux-headers-7.0.0-48` | the same file |
| Second round: `objdump` of `_dl_aux_init`, `_start` and the use of `__libc_enable_secure` in `vertex-staticnb-release` | the C library compares the tag's eight bytes, as the entry does |
| Second round: a script that looks in each cited range of the sources for the words it is cited for | 29 ranges, all found |
| Second round: U1, the pinned text and the table of eighteen sentences, compared with those of `8e6ed4f` | unchanged |
| Third round: U1's quoted terms, the pinned text and the eighteen sentences, compared with those of `6381028` | unchanged |
| Third round: the item in ADR-0011, compared with the one ADR-0017 quotes; the root `Cargo.toml` without its comments, compared with that of `6381028` | equal, both |
| Fourth round: `board.json` read and written again | the same bytes; and every task but VTX-035 is as it was |
| Fourth and fifth rounds: a script that looks for the new quotations of ADR-0011, 0012 and 0015 in the lines cited, and compares those records with `9559c12` | 19 quotations, all found; ADR-0011 differs in line 734 only, ADR-0015 in its six lines only; the pinned diff is the same bytes as before |
| `/usr/bin/python3 -I orchestration/check_board.py` | "Validated 36 tasks; dependency graph is acyclic." |

The scripts were in the session's scratch folder and are not kept.

**Expected first.** Before the searches, but after reading ADR-0015 and most of ADR-0011, I wrote down: about 17 sentences of ADR-0011, each by its place; one row for ADR-0010's requirement 6; no governance file; two or three sentences of the harness; nine system calls in nb. Found then: 18, the one not expected being line 1092 (three more since, and five of ADR-0012: the fourth round, below); that row; none; four sentences in three files; nine.

## Skipped tests and why
- I did not compile the pinned text, run the entry, or run the changed test of the sources: the brief rules out a build. The reviewer agent did (fifth round, below), and I ran none of it again.

## Correctness/security review notes
Where a reviewer's doubt is best spent:
- **The device check.** In secure-execution mode the C library requires the null or the full device. The entry keeps whatever file it opens at `/dev/null`. ADR-0015 decided it; ADR-0017 names it as a judgement.
- **S8, the width of the vector's tag.** The entry compares eight bytes. The ABI types the tag as an `int` and promises nothing of the other four; the kernel's source, v7.0, writes all eight. The record says what the entry would do otherwise, and why nb's compare stays.
- **The failing `F_SETFL`.** On the null device, in v7.0, only a security module or a filter can refuse it. For another file at `/dev/null`, that is not established. The argument still is that nothing in the command can notice the flag.
- **S9, what a system call destroys.** The ABI's text says it in a section it calls informative only. The kernel's entry code is not among the stored sources and was not read.
- **The list of lines that stay true**, line 754 among them.

## Known limitations and outstanding questions
For the coordinator:
1. **Places to fill in**: "#NNN" in ADR-0017 (the status, the reviewers, the evidence and the quoted item) and in ADR-0011, line 734; the reports' comment ids; `head_sha` on the board.
2. **`orchestration/tasks/README.md`**, the board's reading copy, still gives VTX-035 as `backlog`. It is not in VTX-035's paths, and the board decides where the two differ.
3. **A filter that kills a call the entry adds** ends a start by SIGSYS where today's command can give a status. It is of issue #98's kind, argued and not run, and ADR-0015 records only filters that count.
4. **A measurement for the implementing step**: making `F_SETFL` fail in secure-execution mode may be possible after all, with a filter installed under `CAP_SYS_ADMIN` instead of `no_new_privs` (ADR-0017, "Validation", 6). Not tried.

## Review findings and resolution
The coordinator read the draft at `8e6ed4f` and asked for a second round, in which the safety argument rests on the ABI's text and the kernel's source where it had rested on memory or said "not established":
- S2, S3, S4 and S7 now cite them, S1 also the kernel's. S8 is new. What ends each loop of the walk is said, with its bound.
- "Can it fail?" goes through each error that `fcntl(F_SETFL, 0)` can give.
- No source contradicts the pinned text, and U1, that text and the list of sentences did not change.

The coordinator accepted that round at `6381028` and asked for a third, which puts U1 forward and applies the texts. It also answers two older points: `.claude/skills/vertex-task/SKILL.md`, line 26, now names `no_mangle`, `export_name` and `link_section`, which W4 added to the rules; and the root `Cargo.toml`'s comments name U1, as the reviewer agent of #118 found they would need to (comment 7959007992, R118b-2).

**Fourth round.** A Claude specification guardian agent read `ea51942` and answered ADR NEEDED, this record being that ADR, with four text fixes before acceptance. The coordinator checked them; so did I, and all hold:
- **B1**, ADR-0017 said that all the implementing step changes is in ADR-0015's V5 and was chosen. Corrected: V2, V2a, V3 and V5, and the end by SIGSYS under a filter that kills an added call, which was not put to the owner.
- **B2**, what the owner is told: point 4 says what follows from keeping the file at `/dev/null`, as far as V2a's rows show; SIGSYS is a point of its own; the pinned text was not compiled when this was written; the cost of overruling, before and after the implementation. Seven points now.
- **B3**, U1's terms: term 2 excludes directives that read a file; term 3 makes every later change to the entry's text an amendment. The other directives a reader may think of are answered in one paragraph after the terms.
- **B4**, sentences missed: ADR-0011, lines 797 and 1132, and ADR-0012, lines 538 and 910. A search of every record in `docs/decisions/`, the harness, the code's comments and the architecture documents for the kind (that no rule is narrowed; the file's length, hash or line numbers; what the exception's files hold) found four more: ADR-0011, line 311 ("holds only the pinned function", which W4 does not name either), and ADR-0012, lines 896, 899 and 900. ADR-0011, lines 188, 433 and 1317, are of the kind and stay, as records of the weighing at X3's acceptance. So twenty-one sentences of ADR-0011, and five of ADR-0012.
- **Nonblocking**: term 1 says "the identifier"; term 5 says what #66 does not cover; "Alternatives" says that only (a) was built.
- ADR-0015's corrections are R118c-1's, by the reviewer agent of `1499cb1`, and line 281's. Those on the board are the coordinator's, the guardian agent's of `1499cb1`, and ChatGPT's (review 6464360358): all of #66's rule stands, not two examples.

**Fifth round.** A Claude reviewer agent read `ea51942` and requested changes. It found no error in the pinned text. I checked each finding against the files, and all hold:
- **A35-1** (P2, blocking), two of the kinds of probe cannot be refused by a finding that today's rules lack. ADR-0017 now has a table of which finding refuses each kind, before and after, and Validation 2, the list of what no rule reads and "Rationale" agree with it. For the kinds that today's rules refuse alike, it asks that the probe be seen to fail with the rule it rests on taken out.
- **A35-2** (P3) is the guardian's B3, answered in the fourth round (term 2); the fifth adds the agent's measurement.
- **A35-3** (P3), S9, with its source; each row of the steps after the walk says what it keeps by it. The report counts up to nine calls. A start can make more, where a descriptor lands on another number, so the record gives no number.
- **A35-4** (P4), `rules_start_tests.rs`, line 253.
- **A35-5** (P4), a symbolic link at `/dev/null` gives the placeholder: "Judgements" and the owner's point 4.
- **What the agent measured** is recorded as its measurement: what was compiled, under "The pinned text"; the 37 cases of the entry run alone, under a mark of their own, [E], which is said not to be a start in secure-execution mode. Validation 6 names the steps it had called "not run", and asks for the same ones.
- The evidence folder holds the harness, the disassemblies and the output of the test of the sources, which I read. It does not hold the output of the harness or of the probes: for those the record rests on the agent's report. The report does not give the result of the harness's last case, a filter that kills `F_SETFL`, so the owner's point 5 still says argued.

## Next ready tasks and blockers
- This record's pull request: a specification guardian's report, a reviewer agent's approval, an exact-head cross-vendor review, and the owner told.
- **What the implementing step takes from here**, after that merges: the pinned text, byte for byte; the changes to the test of the sources and its new probes, written first (ADR-0017, "How the test of the sources changes"); and the seven points of its "Validation". The harness's sentences on the entry say "once VTX-035's implementing step merges", so they need a last edit after it, as line 23 of `vertex-task/SKILL.md` did for VTX-026.

## Owner approval if applicable
None is asked for here. The owner is told at acceptance, and may overrule.

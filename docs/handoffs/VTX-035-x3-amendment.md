# Engineering handoff

Task ID: VTX-035, its first step: the amendment of ADR-0011 X3, as ADR-0017
Primary: Claude (implementer agent)
Reviewer: none yet
Branch: `docs/VTX-035-x3-amendment`
Base SHA: `b1644a4` (`main`); `main` at `9559c12` (#118) is merged in at `58186a9`, and at `d5f14ce` (#92) at `d83a235`
Head SHA: the branch's head, which the report to the coordinator names
Status: ADR-0017's U1 is put forward for acceptance, in pull request #119, with the texts that its acceptance applies. Nothing is implemented. The coordinator pushes the branch; this agent pushed nothing.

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
- `orchestration/tasks/README.md`, one word: VTX-035's state, `in_progress`. The file is not in VTX-035's paths; the coordinator assigned me this word, as its integration.
- `orchestration/tasks/board.json`, VTX-035's object only: `status`, `base_sha`, `branch`, and three sentences of its acceptance. `head_sha` stays null until the coordinator's record after the merge.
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
`orchestration/checks.sh` on `01307da`, the head of the seventh round: exit 0, every check passed. The eighth changes no code; the report to the coordinator gives its run. Its test runs together: 757 passed, 0 failed, 3 ignored; the test of the sources: 159 passed; doctests: 0 in each of 3 crates. `target` was removed after. The entry is not in that code, so these runs say nothing of it.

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
| Sixth round: `sha256sum -c SHA256SUMS` in `VTX-035/rerun-2026-12-22`, and the two builds' rows compared with the pipes' numbers set aside | all six OK; the 37 rows equal, 23 of which reach `_start` |
| Sixth round: `objdump` of `_dl_aux_init` and `__libc_check_standard_fds` in `vertex-staticnb-release` | the C library stores the lower four bytes of `AT_SECURE`; an open that lands on another number ends in `hlt` |
| Seventh round: `sha256sum -c SHA256SUMS` in `VTX-035/review-db54b96`, and a script of my own that counts its rows | all OK; the counts that ADR-0017 gives under [W] |
| Seventh round: that agent's `model.py`, read, then run on its 3,456 rows of each build | 0 rows differ from the model |
| `/usr/bin/python3 -I orchestration/check_board.py` | "Validated 36 tasks; dependency graph is acyclic." |

The scripts were in the session's scratch folder and are not kept.

**Expected first.** Before the searches, but after reading ADR-0015 and most of ADR-0011, I wrote down: about 17 sentences of ADR-0011, each by its place; one row for ADR-0010's requirement 6; no governance file; two or three sentences of the harness; nine system calls in nb. Found then: 18, the one not expected being line 1092 (three more since, and five of ADR-0012: the fourth round, below); that row; none; four sentences in three files; nine.

## Skipped tests and why
- I did not compile the pinned text, run the entry, or run the changed test of the sources: the brief rules out a build. Two reviewer agents did, and the coordinator (fifth to seventh rounds, below).

## Correctness/security review notes
Where a reviewer's doubt is best spent:
- **The device check.** In secure-execution mode the C library requires the null or the full device. The entry keeps whatever file it opens at `/dev/null`. ADR-0015 decided it; ADR-0017 names it as a judgement.
- **S8, the width of the vector's tag.** The entry compares eight bytes. The ABI types the tag as an `int` and promises nothing of the other four; the kernel's source, v7.0, writes all eight. The record says what the entry would do otherwise, and why nb's compare stays.
- **The failing `F_SETFL`.** On the null device, in v7.0, only a security module or a filter can refuse it. For another file at `/dev/null`, that is not established. The argument still is that nothing in the command can notice the flag.
- **S9, what a system call destroys.** The ABI's text says it in a section it calls informative only. The kernel's entry code is not among the stored sources and was not read.
- **The list of lines that stay true**, line 754 among them.

## Known limitations and outstanding questions
For the coordinator:
1. **A filter that kills a call the entry adds** ends a start by SIGSYS where today's command can give a status. It is of issue #98's kind. It is measured for all three calls in secure-execution mode, and the owner is told. ADR-0015 records only filters that count.
2. **Two wrong or refused answers together**: a refused `close` of a number below N lets the placeholder land on N, and the entry goes on with `/dev/null` on the lower number. Seen in the entry run alone, not in a start in secure-execution mode.
3. **A measurement for the implementing step**: `F_SETFL` can be made to fail in secure-execution mode, by a filter installed after the nested namespace is made (ADR-0017, "Validation", 6). The reviewer agent did it on its own builds; the step does it on the recipe's executable.
4. **A question of the specification**, left open: what the compiler may do where the operating system answers falsely (ADR-0017, "Where the specification does not decide"). The coordinator carries it, with the end by SIGSYS of item 1, to an issue and to VTX-011's release evidence, after the merge. Neither is waived.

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
- In that round the evidence folder did not hold the output of the harness or of the probes, and the record rested on the agent's report. The sixth round settles that.

**Sixth round.** The coordinator accepted rounds four and five, opened pull request #119 at `279da3a`, and ran the reviewer agent's harness and probes again (`VTX-035/rerun-2026-12-22` in the evidence folder; its SHA-256 list passes). I read that output and compared each [E] of the record with its row:
- **[E]** now cites the coordinator's output, of a debug and a release build, whose 37 rows are the same but for the numbers of pipes, and each cell names its row.
- **Corrected, since it said more than is so**:
  - `fcntl(N, F_GETFD)`, another error than `EBADF`: the record said that N is then left to the C library and W4's start. That holds only where no higher number is closed. Else the entry ends with status 2 and the higher number's line ("F_GETFD(0) answers EPERM though closed, ccu").
  - A refused `close(M)`: the record said that the placeholder then misses N. The row shows it for an M above N. For an M below N it can land on N, by the pinned text; no row has that case.
  - The walk: the 500,000 words were made up, not environment strings.
  - A refused mask: the row shows an end by SIGXFSZ. SIGPIPE is argued.
- **Added**: `AT_SECURE` with only an upper bit set, which the entry takes as secure and the C library would not. The kernel's field is one bit, so v7.0 gives 0 or 1.
- **The filter that kills `F_SETFL`** ended the entry run alone by signal 31. The passage on such a filter and the owner's point 5 say so, and what is still argued.
- **The table of the probes** agrees with the two logs, row by row. The logs also show the entry's own `global_asm` under today's rules in every probe, which the record now says.
- None of these touches the pinned text or U1's terms.

**Seventh round.** On `db54b96` the specification guardian agent found nothing blocking (comment 7960189643), and a fresh reviewer agent approved with four P4 suggestions (comment 7960418045). I checked each against the files, and all hold:
- **R119-1**, and the guardian on the reviewers' line: ADR-0017's line 6 cites the two reports with their head, and says that the pull request does not merge before the reports on its final head are posted.
- **R119-2**: this handoff's status line.
- **R119-3**: where a closed descriptor is reported open and the higher closed number is 2, nothing is written. The step table says so, and that it is so whenever 2 is closed.
- **R119-4**: the name of the test at line 69 of `unsafe_exception.rs` is among what the implementing step changes.
- **The guardian's points**:
  - The sentence that line 1152 of ADR-0011 gains names the addresses among the calls' arguments. The claim stands nowhere else for the entry, and not in the pinned text.
  - ADR-0012's lines 464 and 939 are named as option A's to bring up to date, in the implementing step. ADR-0015's list lacks them.
  - "Consequences and risks" and the owner's points agree that question 1 did not name two things.
  - ADR-0011's lines 324, 325 and 331 are in the list of those that stay true, with 774.
  - What the compiler may do where an answer is false is a new open question.
- **What that agent ran** has a mark of its own, [W]: the pinned text as the whole command, in secure-execution mode, under filters too. I read its rows and counted them. The points of "Validation" are asked of the implementing step as before; point 6 says how the filter is installed.
- **The owner's points** are rewritten for a reader who has not followed the work. There are eight, so the numbers in the rounds above are of the older list.

**Eighth round.** On `01307da` the guardian agent asked for three sentences (comment 7960690367), and the reviewer agent requested changes (the comment after it). All hold, by the rows:
- **B1, R119-5**: the owner's point 2 said that the command ends with status 2 where `/dev/null` cannot be opened. That was my error. The stand-in comes first, and the command goes on: with no `/dev/null`, 82 of 152 rows with a descriptor closed give 0 or 1. I read every other sentence on this in the record, the pointer in ADR-0011, the harness and `Cargo.toml`: none says it.
- **B2, R119-6**: point 5 says what kind of file, with what access, and what was measured. The rows also narrow it in two ways that the reports do not name: the file must be readable too, and the replaced link was measured for standard output and error, not input.
- **B3, R119-8**: "Consequences and risks" says that ADR-0015 does not record the end by SIGSYS, and that it was not chosen with option A.
- **R119-7**: both builds' 72 rows at the limits are cited.
- **R119-9**: the `F_GETFD` row says which rows show today's crash as the filter's doing, and that what lands on N may be the placeholder alone. The open question says where nothing is written; that is so too where an open descriptor 2 is reported closed.
- **Nonblocking**: point 3 says that every other rule stands, and point 6 tells the owner of the open question.
- Found on the way: point 7 now says that 18 of the runs waited, on a FIFO at `/dev/null` that the command line itself read. nb's stored rows wait in the same 18.
- **`main` at `d5f14ce` (#92) is merged in.** It changes no file whose lines ADR-0017 cites. `docs/architecture/targets.md` and `docs/rfcs/0004-target-independence.md` hold no sentence that U1 makes false, and are not edited. For whoever next edits `targets.md`:
  - line 38 (S14) cites ADR-0011's line 738, which this pull request's pointer moves to 739. It names W4 as what amends X3, and not U1, which is true of what the row is about. Its "Until VTX-026's implementing step merges" is out of date on `main` already.
  - line 39 (S15) lists what W4's start assumes of the host. Once the entry is in, its own assumptions (S1 to S9 of ADR-0017) are in no row.
  - line 100 (K2) cites lines 4 to 22 of the exception's file, by the revision its method names, `5f8702b`.

## Next ready tasks and blockers
- This record's pull request: a specification guardian's report, a reviewer agent's approval, an exact-head cross-vendor review, and the owner told.
- **What the implementing step takes from here**, after that merges: the pinned text, byte for byte; ADR-0012's lines 464 and 939, with what ADR-0015 lists; the changes to the test of the sources, the name of one test among them, and its new probes, written first (ADR-0017, "How the test of the sources changes"); and the seven points of its "Validation". The harness's sentences on the entry say "once VTX-035's implementing step merges", so they need a last edit after it, as line 23 of `vertex-task/SKILL.md` did for VTX-026.

## Owner approval if applicable
None is asked for here. The owner is told at acceptance, and may overrule.

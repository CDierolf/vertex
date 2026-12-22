# Engineering handoff

Task ID: VTX-035, its first step: the amendment of ADR-0011 X3, as ADR-0017
Primary: Claude (implementer agent)
Reviewer: none yet
Branch: `docs/VTX-035-x3-amendment`
Base SHA: `b1644a4` (`main`)
Head SHA: the branch's head, which the report to the coordinator names
Status: ADR-0017 drafted, Proposed, with a second round on its safety argument. Nothing is implemented, and nothing is pushed.

## Scope and acceptance criteria
The record that ADR-0015's condition 3 and question 4 ask for, before any code: an explicit, narrow exception in X3 for the entry's `global_asm!`, the entry's safety argument, and every sentence of ADR-0011 that the exception makes false. VTX-035 is on the board only once pull request #118 merges, so there is no board object to update here.

## Specification and ADR references
- ADR-0011 X3 and ADR-0012 W4, at `b1644a4`.
- ADR-0015 as pull request #118 accepts it, at `065698d`. The draft began on `e2f669c`; the two have the same lines, and questions 1, 3 and 4 are the same. V0 to V9 are on `main` too, as #114 merged them.
- For the safety argument, since the second round: the x86-64 psABI's `low-level-sys-info.tex` (master, 2026-12-22) and Linux v7.0's `fs/binfmt_elf.c`, `fs/fcntl.c`, `drivers/char/mem.c` and `arch/x86/include/asm/elf.h`. The coordinator fetched them. They are in `VTX-035/sources` of the evidence folder, which is not in the repository, with their SHA-256.
- No specification text changes.

## Implementation and files changed
- `docs/decisions/0017-secure-execution-entry.md`, new.
- This handoff, new.

Nothing else: not ADR-0011, the code, the tests, the harness or the board.

## Decisions (accepted vs proposed)
All proposed, in ADR-0017:
- **U1**: one `global_asm!`, in the pinned file only, counted by name. Recommended over a naked function and over an assembly object built by the recipe.
- **The pinned text**, whole, as a diff in the record. Its code is nb's, line for line; only comments differ. A byte that differs later is an amendment of U1.
- **The template is string literals only**, so that no `include_str!` moves the code out of the pinned file.
- **The entry does not read the result of `fcntl(F_SETFL)`**, by the argument in the record.
- **The manifest of `vertex-xfsz` stays as it is.** Its description does not name the entry. The other choice is to change it and its pinned copy, and `tools/cli/xfsz/Cargo.toml` is not in VTX-035's paths.

## Exact test commands and observed results
Nothing was built, and no code of the repository was run. What was run reads text:

| Command | Result |
| --- | --- |
| The extraction and `git apply` that ADR-0017 gives, on `tools/cli/xfsz` of `b1644a4` in a scratch directory, then `sha256sum` | `172a5e8f…`, the SHA-256 the record states |
| `VTX-030-entry.patch`, then `VTX-030-entry-nb.patch`, applied to the same file | The first gives `ba5df0a6…`, the evidence folder's `lib-static.rs`. With comments and blank lines left out, the second's 327 lines equal the pinned text's |
| `rustfmt --check --edition 2024` (1.100.1) on the pinned text | exit 0 |
| A script that compares the record's quotations with the lines it cites | 77 compared. One was flagged for a full stop outside the quotation marks; the others match |
| `readelf`, `objdump` and `sha256sum` on `vertex-staticnb-release` | `b13ddf66…`; no `PT_INTERP`; `e_entry` is `vertex_entry`; 92 instructions, nine `syscall` sites |
| Second round: `sha256sum -c SHA256SUMS` on the five sources | all five OK |
| Second round: `diff` of v7.0's `elf.h` and the host's, in `linux-headers-7.0.0-48` | the same file |
| Second round: `objdump` of `_dl_aux_init`, `_start` and the use of `__libc_enable_secure` in `vertex-staticnb-release` | the C library compares the tag's eight bytes, as the entry does |
| Second round: a script that looks in each cited range of the sources for the words it is cited for | 29 ranges, all found |
| Second round: U1, the pinned text and the table of eighteen sentences, compared with those of `8e6ed4f` | unchanged |
| `/usr/bin/python3 -I orchestration/check_board.py` | "Validated 34 tasks; dependency graph is acyclic." |

The scripts were in the session's scratch folder and are not kept.

**Expected first.** Before the searches, but after reading ADR-0015 and most of ADR-0011, I wrote down: about 17 sentences of ADR-0011, each by its place; one row for ADR-0010's requirement 6; no governance file; two or three sentences of the harness; nine system calls in nb. Found: 18, the one not expected being line 1092; that row; none; four sentences in three files; nine.

## Skipped tests and why
- `orchestration/checks.sh`: not run. The brief asks for it only if something it checks changes, and only two Markdown files do.
- The pinned text was not compiled, and the test of the sources was not run on it: the brief rules out a build.

## Correctness/security review notes
Where a reviewer's doubt is best spent:
- **The device check.** In secure-execution mode the C library requires the null or the full device. The entry keeps whatever `/dev/null` leads to. ADR-0015 decided it; ADR-0017 names it as a judgement.
- **S8, the width of the vector's tag.** The entry compares eight bytes. The ABI types the tag as an `int` and promises nothing of the other four; the kernel's source, v7.0, writes all eight. The record says what the entry would do otherwise, and why nb's compare stays.
- **The failing `F_SETFL`.** On the null device, in v7.0, only a security module or a filter can refuse it. For another file that `/dev/null` leads to, that is not established. The argument still is that nothing in the command can notice the flag.
- **The list of lines that stay true**, line 754 among them.

## Known limitations and outstanding questions
For the coordinator:
1. **The harness's four sentences** (ADR-0017, "The charter and the harness") are outside VTX-035's `allowed_paths` at `065698d`. They need a change of their own, or the paths widened, before the implementing step is briefed.
2. **An older gap in the same place**: `.claude/skills/vertex-task/SKILL.md`, line 26, does not name `no_mangle`, `export_name` and `link_section`, which W4 added to the rules.
3. **ADR-0015, line 281**, cites "item 2, lines 348 and 349" as made false. Those are the lines on `unsafe` and `unsafe_code`, which stay true. The one on `global_asm` is the next, 350 in W4's numbering and 352 on `main`.
4. **A filter that kills a call the entry adds** ends a start by SIGSYS where today's command can give a status. It is of issue #98's kind, argued and not run, and ADR-0015 records only filters that count.
5. **A measurement for the implementing step**: making `F_SETFL` fail in secure-execution mode may be possible after all, with a filter installed under `CAP_SYS_ADMIN` instead of `no_new_privs` (ADR-0017, "Validation", 6). Not tried.

## Review findings and resolution
No review yet. The coordinator read the draft at `8e6ed4f` and asked for a second round, in which the safety argument rests on the ABI's text and the kernel's source where it had rested on memory or said "not established":
- S2, S3, S4 and S7 now cite them, S1 also the kernel's. S8 is new. What ends each loop of the walk is said, with its bound.
- "Can it fail?" goes through each error that `fcntl(F_SETFL, 0)` can give.
- No source contradicts the pinned text, and U1, that text and the list of sentences did not change.

## Next ready tasks and blockers
- Blocked on pull request #118, which accepts ADR-0015 and puts VTX-035 on the board.
- Then this record's pull request: a specification guardian's report, a reviewer agent's approval, an exact-head cross-vendor review, and the owner told. The implementing step follows its acceptance.

## Owner approval if applicable
None is asked for here. The owner is told at acceptance, and may overrule.

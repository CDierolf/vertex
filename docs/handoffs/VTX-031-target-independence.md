# Engineering handoff

Task ID: VTX-031
Primary: Claude (implementer agent)
Reviewer: none of this revision. The reviews of earlier heads are listed in the RFC's header and answered in the tables at the end; none is independent.
Branch: `docs/VTX-031-target-independence`
Base SHA: `4b95dda`, the board's base for the task. The documents were first written on `5f8702b`.
Head SHA: the commit that holds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `00c37f7` and `742d70a` (the first draft and the record of its checks); `d0068ae`, `8983a36`, `88938cc`, `fa9923b`, `a2a8ff0` and `56b4d45` (the first six revisions); and the coordinator's commits `073079b`, `fb54c5c`, `9be84ff`, `ac62cf3`, `9759c21`, `7b7e92e`, `70c1867` and `0b6a5fa` (merges of `main`, the last at `576d2f4`, and board changes).
Status: Proposed. A design draft, started in parallel with the remaining v0.1 work by the owner's decision in the coordinator's session of 2026-12-11. This seventh revision, in one commit on `0b6a5fa`, answers R92-60, R92-61 and R92-62 of a Claude reviewer agent's same-vendor agent review of `70c1867` (pull request #92, comment 7856371372), and records the owner's answers of 2026-12-18, as the coordinator reports them: the three clauses of decisions 2 and 4 that the questions of 2026-12-17 had left out (comment 7856669498, which also corrects comment 7808329230), and Owner decision 13 (comment 7856168873). After it no Owner decision of VTX-031 waits. The answers accept no text, and this revision accepts nothing: the RFC and `targets.md` stay Proposed, and acceptance is the coordinator's step by the first row of the RFC skill after review. VTX-012's branch is not touched, and the shared table does not change.

## Scope and acceptance criteria
A design task. No backend, executable writer or runtime for another target is built. The acceptance text of VTX-031 in `orchestration/tasks/board.json` is the definition of done. Each clause is answered in:
- **Measure the compiler as it stands**: `docs/architecture/targets.md` section 1, fifty-eight entries, each with its file and line or its section; where `main` has moved a cited line or changed a cited record since, re-read at `0b6a5fa`.
- **The accepted decisions that assume Linux, each named**: `targets.md` section 1a, S1 to S17, with what is not accepted said in the paragraph that opens it. S14 and S15 now name what ADR-0012's W2 and W4, accepted by pull request #75, add.
- **Each of issue #84's points, with its disposition**: RFC, "Issue #84, point by point".
- **Decide the boundaries**: `targets.md` sections 2 (B0–B7) and 5. **Propose tiers and what each needs**: RFC, "Tiers of targets and their evidence"; Owner decisions 1, 2 and 10, on which it rests, answered (2 in two parts, on 2026-12-17 and 2026-12-18).
- **Which choices bind VTX-012 and VTX-013**: RFC, "Implementation dependencies", and the table "What this leaves to other tasks", byte-identical to VTX-012's RFC-0003.
- **Weigh the issue's order of work**: RFC, the last row of the issue #84 table (Owner decision 3, answered).
- **The evidence the issue asks for**, with emulation and skips reported: RFC, the tiers, the evidence record and "Conformance tests".
- **Owner-reserved matters** (tiers that promise support, roadmap, SDK licences, signing, distribution, cost): RFC, "Owner decision", thirteen items, all answered as recommended, as the coordinator reports the sessions; 13 in one word whose reading is the coordinator's.
- **Issue #86's three boundary points**: RFC, "Issue #86: what belongs to the boundaries".
- **The first refactoring steps**: RFC, R0–R4, with the gate that compares output.

## Specification and ADR references
The specification at `0b6a5fa`: sections 4.4, 5.2–5.4 (l.276), 6.1–6.3 (l.327; l.399; W2's paragraphs at l.401–407; Z4 at l.411–412), O7 and O8. ADR-0001 (Proposed), ADR-0004 (S7), ADR-0005 (l.34, l.35, l.77, T1, T4, T5), 0006 (l.74), 0008, 0009 (l.52, l.122, l.123, l.133), 0010, 0011 (X3's sentence at l.738; the pointer to its amendment by pull request #75 at l.731) and 0012 (l.3–5, the status of each answer; "Where `/dev/null` cannot be opened" at l.175; W4's "The complete amendment of ADR-0011 X3" at l.879, its sentence on where the modules are compiled at l.886, and `.init_array`). `.github/workflows/ci.yml` l.37 and l.82. `docs/architecture/compiler.md` (l.3, l.11, l.19, l.21, l.22), `AGENTS.md`, `PROJECT.md` (l.8), `ROADMAP.md`, `PILLARS.md` and `GOVERNANCE.md`. `compiler/codegen/x86_64/bound.rs` l.23 and l.31, `x86_64/mod.rs` l.274–292 and `x86_64/generate/function.rs` l.146 and l.173, unchanged by `main`'s merge. Pull request #92's comments 7856371372 (the review of `70c1867`, with the coordinator's dispositions), 7856669498 (the correction and the answer on decisions 2 and 4), 7856168873 (decision 13) and 7808329230 (the answers of 2026-12-17), and its review 6309782835 (ChatGPT's re-review of `ac62cf3`), read with `gh api`. Issues #84, #86 and #48, read from the coordinator's copies in earlier revisions, not again; they are design input. VTX-012's RFC-0003 at `124df8d`, for the shared table.

## Implementation and files changed
Sizes in bytes, before this revision (`0b6a5fa`, where `main`'s merge left the three files as they were at `70c1867`) and after it:

| File | Before | After |
| --- | --- | --- |
| `docs/architecture/targets.md` | 37,033 | 38,124 |
| `docs/rfcs/target-independence.md` | 42,388 | 44,178 |

- `targets.md`: the status names the answers of both days. §1's method says which entries were re-read at `0b6a5fa` and why. The paragraph opening §1a says ADR-0012's W2 and W4 are accepted by pull request #75 (`84e305b`), W1 by #71, and W3 has no status, leaving ADR-0001 as the one record cited that is not accepted. S12's Z4 is l.411–412. S14 cites X3's sentence at l.738 as W4 amends it, says W4's start is compiled only on Linux x86-64, and that the code stays as X3 was accepted until VTX-026's implementing step merges. S15 cites "Where `/dev/null` cannot be opened" at l.175 and W2's paragraphs of spec §6.3 at l.401–407, naming what they hold that rests on Linux, and W4's start (R92-60). H1's second `runs-on` is l.82, found while re-reading. B5's veneer sentences name calls and branches (R92-61).
- The RFC: the header lists the review of `70c1867` and ChatGPT's re-review of `ac62cf3` (R92-62 (b)), records the answers of 2026-12-18, and says no Owner decision waits. The owner list's preamble says the questions of 2026-12-17 carried summaries of the recommendations, as the coordinator's correction says, and names the second day. "What rests on the answers" gains the places resting on decision 7 that it lacked (R92-62 (a)). Decisions 2 and 4 record both days, and 13 its answer.
- This handoff, rewritten for this revision.

This revision changes no board file, and no source, specification or decision; it merges nothing more from `main`.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **W2 and W4 folded into S14 and S15**, not given entries of their own, so §1 keeps its fifty-eight entries and the RFC its count. S15 names, from W2's text, what rests on Linux or on a Unix C library: `O_PATH`, `/dev/stdin`, `/dev/fd/1`, `/proc/self/fd/2`, `LD_PRELOAD`, the C library and its dynamic loader; and W4's start, called from `.init_array`. S14 now says that W4 is accepted but the code is still X3's until VTX-026's implementing step merges (ADR-0011 l.731).
2. **H1's `ci.yml` l.68 corrected to l.82.** The reviewer did not name it; `main`'s new CI step moved it, and the method sentence names it among the entries re-read.
3. **R92-62 (a) by adding, not by narrowing the handoff's "every".** Each place the reviewer names says what places already listed say: an OS layer other than Linux's uses the platform's system interface, which decision 7(b)'s own text names, "WASI's imports" included. So B0's minimum version choosing imports, B5's import slot and the imports wanted, B7's WASI imports and the shared table's "an import elsewhere" are added under 7(b). Searching both documents for imports, linkers and libc found three more, added too: "Why"'s sentence on independence (7(a) and 7(b)), the amendment of ADR-0005 l.35 under "Specification text needed later" (7(b)), and the paragraph after §5's table (7(b)). Not added, because each would read the same whatever 7 had said: the shared table's FFI row, which leaves to the FFI task when an external linker may be used; the inspection of imports under "Conformance tests", which holds for an artifact with none; B5's platform loaders. "System library" in 7(b)'s entry became "system interface", since WASI's imports are not a library.
4. **Decisions 2 and 4 recorded from the two reports alone.** Each names what the owner said yes to on 2026-12-17, in the words comment 7808329230 gives or by the clause it lacked, and the clauses answered on 2026-12-18, in the words of comment 7856669498, which says the two are answered as the RFC states them. The coordinator's disposition under the review (comment 7856371372) says more of what the owner was shown for decision 4; I did not record it, the brief naming the two reports.
5. **Decision 13** is recorded as VTX-012's decision 12 is: the date, the owner's word, the coordinator's reading of it, and that the reading is the coordinator's, who undertakes to say so if it is wrong. The four answers offered are not named.
6. Kept from earlier revisions: calls between functions as relocations, now every branch or call that leaves its function, with the inversion of a conditional branch where its range is shorter; veneers at the end of the function the relocation leaves; no load-address relocations on Linux; the floor; the stack rule.

## Exact test commands and observed results
Decided before the text was changed, as checks of the text: each line the reviewer names, re-read on `0b6a5fa`, says what the document cites it for; no sentence of the RFC, `targets.md` or this handoff says decision 13 waits or was not asked; the shared table keeps its 5,522 bytes and sha256 `4dc28ed6…dcb8`, the same as RFC-0003's at `124df8d`.

| Finding | Re-read on `0b6a5fa` | As the text stood at `70c1867` | Now |
| --- | --- | --- | --- |
| R92-60 | ADR-0012 l.3–5 | "only W1 is accepted: W2 is Proposed" (l.4–5) | W1 by #71, W2 and W4 by #75 (`84e305b`), W3 without status (l.3–5) |
| R92-60 | spec l.411–412, Z4 | l.403–404 | l.411–412 |
| R92-60 | ADR-0012 l.175, "Where `/dev/null` cannot be opened" | l.157 | l.175 |
| R92-60 | ADR-0011 l.738, X3's sentence; l.731, the pointer to W4's amendment | l.737, the sentence as accepted | l.738, as W4 amends it (ADR-0012 l.886) |
| R92-60 | spec l.401–407, W2's paragraphs | not cited | S15 names what they hold that rests on Linux |
| (found) | `ci.yml` l.82 | H1 cited l.68, now `unshare -r -m true` | l.82, `runs-on: ubuntu-24.04` |
| R92-61 | `targets.md` B5 | "between a call and its veneer"; "Each call then needs at most one" | "between a call or branch and its veneer"; "Each such relocation then needs at most one"; the veneer at the end of the function the call or branch leaves |

- `git diff 70c1867 0b6a5fa` over `compiler/` and `tools/` is empty, so the code that §1 cites is unchanged by `main`'s merge; over the three files of this task it is empty too.
- The shared table, from its heading to the next heading, extracted with `/usr/bin/python3 -I` from this revision's RFC and from `git show 124df8d:docs/rfcs/0003-v0.2-roadmap.md`: 5,522 bytes each, sha256 `4dc28ed66ccd64adb4a08772b7c21d64c284068c64af50fac1a51e3dc314dcb8`, unchanged by this revision.
- A search, sentence by sentence, for "13" beside "wait", "asked" or "not yet" in the RFC, `targets.md` and this handoff finds no sentence that says decision 13 waits or was not asked.
- `orchestration/checks.sh` is run once on the commit that holds this revision, after it is made, with its log in `/tmp/claude-1000/s/865087455363/scratchpad/rev-1218/`, and reported to the coordinator with the commit's SHA, not quoted here, since that would take a further commit.

## Skipped tests and why
None was skipped by choice. The task builds nothing, so it has no tests of its own. "Expectations written before the implementation" applies only as the checks named at the head of the section above.

## Correctness/security review notes
- Every statement about a platform, a format or an ABI that comes from the author's knowledge is marked † and was not checked in this repository. This revision adds none: what S15 says of W2 and W4 is quoted from the specification and ADR-0012.
- Found while measuring, and reported, not fixed: the specification never names the CPU or the format `build` writes (S11); ADR-0001 is still Proposed (S16), which the owner's answer to decision 9 is to change by its own reviewed change; frames up to 2 GiB have no stack probe (C11), which v0.2's step 3 closes.

## Known limitations and outstanding questions
- The RFC's five open questions; the library trap, `Bool` at a C boundary and the RFC's number are in the shared table.
- Whether an AArch64 function with its veneers can exceed 128 MiB is left to the AArch64 task (`targets.md` B5).
- No measurement of compile time or memory was needed or made.
- Not checked in this revision: the issues' texts and the † claims; what the owner meant by "Governance", and what the owner was shown on either day beyond the coordinator's reports; ADR-0012 beyond the lines cited here; whether `main` has moved since `576d2f4`.

## Review findings and resolution
The findings of the review of `70c1867`, each verified against the text before it was changed:

| Finding | Verified | Where it is answered |
| --- | --- | --- |
| R92-60, `targets.md` l.21 false about ADR-0012 on `main`, and four line numbers moved | True: ADR-0012 l.4 says W2 and W4 are accepted once #75 merges, which it did as `84e305b`; Z4, l.175 and l.738 as the reviewer says; spec §6.3 gains W2's paragraphs | `targets.md` §1a's opening paragraph, S12, S14, S15, and §1's method sentence; H1 corrected as well |
| R92-61, veneer sentences naming calls only | True, after B5 gave veneers to branches | `targets.md` B5, *Veneers* |
| R92-62 (a), "What rests on the answers" not naming every place resting on 7 | True for the four places named, and for three more found by search | RFC, "Owner decision", "What rests on the answers"; decision 3 above for what is not added and why |
| R92-62 (b), ChatGPT's re-review of `ac62cf3` missing from the header | True: pull request review 6309782835, a comment | RFC header |

The owner's answers, as the coordinator reports them, and where each is recorded (each item of the RFC's "Owner decision" carries its own):

| Owner decision | Recorded in |
| --- | --- |
| 2 and 4, the three clauses answered on 2026-12-18 (comment 7856669498) | RFC, the header, the owner list's preamble, and items 2 and 4, each with both dates; the correction of comment 7808329230 in the preamble |
| 13, answered on 2026-12-18 (comment 7856168873) | RFC, the header, the preamble and item 13; `targets.md`'s status |
| 1, 3, 5 to 12, answered on 2026-12-17 (comment 7808329230) | As in the previous revision; unchanged |

Earlier findings (R92-1 to R92-43, R92-50, R92-51, R92-GPT-1 to R92-GPT-5, G9293c-1 to G9293c-7, G9293d-1, G9293d-2 and G9293d-3's part on R4's row, and the reports on `742d70a` and `9be84ff`) were answered in `d0068ae`, `8983a36`, `88938cc`, `fa9923b`, `a2a8ff0` and `56b4d45`; the reviewer of `70c1867` found R92-50, R92-51's part beyond (a), G9293d-1 and G9293d-3 answered.

## Next ready tasks and blockers
Merging as Proposed needs no owner answer, and no Owner decision of VTX-031 waits. Nothing is acted on before acceptance. Owed, each by a reviewed change of its own: ADR-0001's status (9), `PROJECT.md` l.8 (7(a)), `ROADMAP.md` (3, 4), and later ADR-0005 l.35 with the first target on another OS (7(b)); decision 5's figure comes back to the owner before anything is bought. After acceptance: R0 (waits for VTX-011), R1, then R2 (after VTX-028, which edits the same trap routine) and R3, then R4; R2, R3 and R4 before v0.2's step 4. R1 needs `compiler/codegen/mod.rs`, which `compiler/lib.rs` l.30–32 reserves to the coordinator, and R1 and R4 edit `docs/architecture/compiler.md`. The coordinator's work, after acceptance: the FFI task, from the shared table's row; VTX-013's entry amended as that table says.

## Owner approval if applicable
Thirteen questions under the RFC's "Owner decision", all answered as recommended, as the coordinator reports the sessions: 1 to 12 on 2026-12-17, with three clauses of 2 and 4, which the questions of that day left out, on 2026-12-18; 13 on 2026-12-18, in the word "Governance", which the coordinator reads as the recommended answer. The answers accept no text.

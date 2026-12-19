# Engineering handoff

Task ID: VTX-031
Primary: Claude (implementer agent)
Reviewer: none of this revision. The reviews of earlier heads are listed in the RFC's header and answered in the tables at the end; none is independent.
Branch: `docs/VTX-031-target-independence`
Base SHA: `4b95dda`, the board's base for the task. The documents were first written on `5f8702b`.
Head SHA: the commit that holds this revision, whose SHA the implementer reports to the coordinator (a file cannot name the commit that holds it). Before it: `00c37f7` and `742d70a` (the first draft and the record of its checks); `d0068ae`, `8983a36`, `88938cc`, `fa9923b`, `a2a8ff0`, `56b4d45` and `6eedd3c` (the first seven revisions); and the coordinator's commits `073079b`, `fb54c5c`, `9be84ff`, `ac62cf3`, `9759c21`, `7b7e92e`, `70c1867`, `0b6a5fa` and `34818d1` (merges of `main`, the last at `576d2f4`, and board changes).
Status: Proposed. A design draft, started in parallel with the remaining v0.1 work by the owner's decision in the coordinator's session of 2026-12-11. This eighth revision, in one commit on `34818d1`, answers R92-70, R92-72 and R92-73 of a Claude reviewer agent's same-vendor agent review of `34818d1` (pull request #92, comment 7858084710). It also records the owner's answer of 2026-12-18, as the coordinator reports it in the dispositions of that comment: four clauses of decisions 7, 8 and 11, which the questions of 2026-12-17 had left out, stand ("Yes, all four"). R92-71, on the pull request's description, is the coordinator's. The answers accept no text, and this revision accepts nothing: the RFC and `targets.md` stay Proposed, and acceptance is the coordinator's step by the first row of the RFC skill after review. `targets.md` does not change, nor does the shared table, and VTX-012's branch is not touched.

## Scope and acceptance criteria
A design task. No backend, executable writer or runtime for another target is built. The acceptance text of VTX-031 in `orchestration/tasks/board.json` is the definition of done. Each clause is answered in:
- **Measure the compiler as it stands**: `docs/architecture/targets.md` section 1, fifty-eight entries, each with its file and line or its section; where `main` had moved a cited line or changed a cited record, re-read at `0b6a5fa`.
- **The accepted decisions that assume Linux, each named**: `targets.md` section 1a, S1 to S17, with what is not accepted said in the paragraph that opens it. S14 and S15 name what ADR-0012's W2 and W4, accepted by pull request #75, add.
- **Each of issue #84's points, with its disposition**: RFC, "Issue #84, point by point".
- **Decide the boundaries**: `targets.md` sections 2 (B0–B7) and 5. **Propose tiers and what each needs**: RFC, "Tiers of targets and their evidence"; Owner decisions 1, 2 and 10, on which it rests, answered (2 in two parts, on 2026-12-17 and 2026-12-18).
- **Which choices bind VTX-012 and VTX-013**: RFC, "Implementation dependencies", and the table "What this leaves to other tasks", byte-identical to VTX-012's RFC-0003.
- **Weigh the issue's order of work**: RFC, the last row of the issue #84 table (Owner decision 3, answered).
- **The evidence the issue asks for**, with emulation and skips reported: RFC, the tiers, the evidence record and "Conformance tests".
- **Owner-reserved matters** (tiers that promise support, roadmap, SDK licences, signing, distribution, cost): RFC, "Owner decision", thirteen items, all answered, as the coordinator reports the sessions: 1 to 12 as recommended, 2, 4, 7, 8 and 11 in two parts (2026-12-17 and 2026-12-18); 13 in one word that the coordinator reads as GOVERNANCE.md's rule as it stands.
- **Issue #86's three boundary points**: RFC, "Issue #86: what belongs to the boundaries".
- **The first refactoring steps**: RFC, R0–R4, with the gate that compares output.

## Specification and ADR references
As in the previous revision, which re-read them at `0b6a5fa`; this revision re-reads none of them, since it changes only the RFC's record of the owner's answers and what rests on them. The specification: sections 4.4, 5.2–5.4 (l.276), 6.1–6.3 (l.327; l.399; W2's paragraphs at l.401–407; Z4 at l.411–412), O7 and O8. ADR-0001 (Proposed), ADR-0004 (S7), ADR-0005 (l.34, l.35, l.77, T1, T4, T5), 0006 (l.74), 0008, 0009 (l.52, l.122, l.123, l.133), 0010, 0011 (l.731, l.738) and 0012 (l.3–5, l.175, l.879, l.886). `.github/workflows/ci.yml` l.37 and l.82. `docs/architecture/compiler.md` (l.3, l.11, l.19, l.21, l.22), `AGENTS.md`, `PROJECT.md` (l.8), `ROADMAP.md`, `PILLARS.md` and `GOVERNANCE.md`.

Read for this revision, with `gh api`, read-only: pull request #92's comments 7858084710 (the review of `34818d1`, with the coordinator's dispositions and the owner's answer on the clauses of 7, 8 and 11), 7856168873 (decision 13), 7856669498 (the correction and the answer on decisions 2 and 4) and 7808329230 (the answers of 2026-12-17). With `git show`, unchanged: VTX-012's RFC-0003 at `14399e2`, the head of `origin/docs/VTX-012-memory-type-rfcs`, for decision 12's wording (l.2, l.107, l.123) and the shared table, and at `124df8d` for the shared table. Issues #84, #86 and #48 were read from the coordinator's copies in earlier revisions, not again; they are design input.

## Implementation and files changed
Sizes in bytes, before this revision (`34818d1`) and after it:

| File | Before | After |
| --- | --- | --- |
| `docs/architecture/targets.md` | 38,124 | 38,124 |
| `docs/rfcs/target-independence.md` | 44,178 | 46,582 |

- The RFC. Every change is inside a line, so the RFC keeps its 199 lines and every line reference to it holds:
  - The header (l.5) lists the review of `34818d1`.
  - l.7 names the four clauses of decisions 7, 8 and 11 answered on 2026-12-18. It gives decision 13's reading as "GOVERNANCE.md's rule as it stands" (R92-70, R92-72).
  - The owner list's preamble (l.181) says the summaries of 2026-12-17 left out four more clauses, from 7(a), 7(b), 8 and 11. It says the coordinator asked on 2026-12-18 whether they stand, and the owner answered "Yes, all four" (comment 7858084710) (R92-72).
  - "What rests on the answers" (l.183) names the places resting on 4 and 5, 8, 9, 10 and 11 that it lacked, and B4's sentence on Android under 7(b). It names more under 12, and says nothing outside the list rests on 6 or 13 (R92-73).
  - Items 7, 8 and 11 (l.193, l.194, l.197) record both days. Item 13 (l.199) gives the reading in the words of comment 7856168873 (R92-70).
- `targets.md`: unchanged.
- This handoff, rewritten for this revision.

This revision changes no board file, and no source, specification or decision; it merges nothing from `main`.

## Decisions (accepted vs proposed)
All are proposed. The ones a reviewer should question first:
1. **R92-70: the reading changed, the recommendation kept.** As #93's RFC-0003 does at `14399e2` (l.123), item 13 keeps its recommendation's own words, "as GOVERNANCE.md states it when the RFC comes to be accepted". It gives the coordinator's reading in the comment's, "GOVERNANCE.md's rule as it stands". The item therefore shows that the two differ; they differ in effect only if GOVERNANCE.md changes before acceptance, as pull request #90 would change it. l.7 said "the recommended answer" and now uses the comment's words, as RFC-0003's l.2 does. So do this handoff's scope and owner sections, which said the same. Decision 13 is now recorded as VTX-012's decision 12 is: the date, the owner's word, the coordinator's reading in the words of the coordinator's comment, and that the reading is the coordinator's, who undertakes to say so if it is wrong. The four answers offered are not named.
2. **R92-72 recorded from the coordinator's report alone, and no wider.** Each item names the clauses in the words of the coordinator's dispositions. "Yes, all four" and the question are quoted only in the preamble. The 2026-12-18 answer is written "yes, asked whether … stand(s)", since the question asked whether the clauses stand, not whether the owner accepts them. Item 8 records both parts of its clause, the cost and licence deferral and the precondition on the tests and `orchestration/capped`, because the dispositions list both under "from 8"; they count it as one of the four.
3. **R92-73 by adding, not by narrowing "each".** The places the reviewer names are added: binding 6 and the shared table's atomics row (4 and 5), `targets.md` §6's two sentences (8), §1a's opening paragraph (9), the 32-bit row (11), and B4's sentence on Android and bionic (7(b)). A search of both documents for "Owner decision" and for each decision's subject words (signing; licence, SDK, store, distribution; macOS host; ADR-0001; hypervisor, emulator; 32-bit; ARM64; the order) found three more, added too:
   - issue #86's second point, which cites decision 10 (l.45);
   - the issue #84 table's sentence that platform signing tools are used (l.33), under 12;
   - "Safety and failure behavior"'s sentence that `build` fails when the tool is missing (l.85), under 12.

   A closing sentence says nothing outside the list rests on 6, which defers, or on 13, so that "each" holds for every number. Not added, because each would read the same whatever the answer had been:
   - l.177, which lists 9, 8 and 12 as answered;
   - `targets.md` §2's diagram, "a platform signing tool": decision 8 puts Apple's tool there whatever 12 said;
   - S11, S16 and Alternative 1 on ADR-0001;
   - "Tiers"'s list of the SDK and signing a tier entry names;
   - the order row's "plus signing".

   "That table's point 3" became "the issue #84 table's point 3", since the shared table is now named before it.
4. **The header names the review of `34818d1`**, which the brief did not ask for, so that the list of reviews stays true.
5. Kept from earlier revisions: calls between functions as relocations, now every branch or call that leaves its function, with the inversion of a conditional branch where its range is shorter; veneers at the end of the function the relocation leaves; no load-address relocations on Linux; the floor; the stack rule.

## Exact test commands and observed results
Written before the text was changed: a script of 39 checks of the text, `/usr/bin/python3 -I expect.py <worktree>`, kept in the session's scratchpad (`/tmp/claude-1000/s/865087455363/scratchpad/tools031/expect.py`) and not committed. It checks:
- that the shared table and `targets.md` do not change, and that the RFC keeps its line count;
- that l.7 and l.199 use "GOVERNANCE.md's rule as it stands", and that neither the RFC nor this handoff gives the reading as the RFC's recommendation or as the recommended answer any longer;
- that items 7, 8 and 11 cite both comments, name their clauses in their answers and end "So it is answered as stated here";
- that the preamble cites comment 7858084710 and "Yes, all four", and that the header names `34818d1`;
- that l.183 names each place the reviewer listed;
- that this handoff has a findings row for each of R92-70 to R92-73 and states the sizes.

Results:
- On `34818d1`'s text: 32 of 39 failed. Of the seven that passed, four were the invariants and two the old sizes. One, "no bare 'that table' after the shared table", passed vacuously.
- One check was itself wrong: it expected 200 lines where the RFC has 199. It was corrected before any text changed.
- After the RFC was edited, two more checks proved wrong and were corrected:
  - the check of item 7 matched Alternative 7 (l.76), which also begins "7. ";
  - the check of "nothing outside this list" was case-sensitive.
- After this handoff was written, one check failed. A sentence of the handoff that describes the checks quoted the two phrases they refuse, and it was reworded. Then all 39 pass.

Other checks:
- The shared table, from its heading to the next heading, extracted with `/usr/bin/python3 -I` from this revision's RFC, from `git show 14399e2:docs/rfcs/0003-v0.2-roadmap.md` and from `git show 124df8d:…`: 5,522 bytes and 20 lines each, sha256 `4dc28ed66ccd64adb4a08772b7c21d64c284068c64af50fac1a51e3dc314dcb8`. This revision does not change it.
- `git diff --word-diff` of the RFC: every change is in l.5, l.7, l.181, l.183, l.193, l.194, l.197 and l.199, outside the shared table (l.133–151).
- `orchestration/checks.sh` is run once on the commit that holds this revision, after it is made, with `PATH=/usr/bin:$PATH` and its log in `/tmp/claude-1000/s/865087455363/scratchpad/checks-031/`. Its result is reported to the coordinator with the commit's SHA, not quoted here, since quoting it would take a further commit.

## Skipped tests and why
None was skipped by choice. The task builds nothing, so it has no tests of its own. "Expectations written before the implementation" applies only as the script of checks described in the section above.

## Correctness/security review notes
- Every statement about a platform, a format or an ABI that comes from the author's knowledge is marked † and was not checked in this repository. This revision adds none.
- Found while measuring, and reported, not fixed: the specification never names the CPU or the format `build` writes (S11); ADR-0001 is still Proposed (S16), which the owner's answer to decision 9 is to change by its own reviewed change; frames up to 2 GiB have no stack probe (C11), which v0.2's step 3 closes.

## Known limitations and outstanding questions
- The RFC's five open questions; the library trap, `Bool` at a C boundary and the RFC's number are in the shared table.
- Whether an AArch64 function with its veneers can exceed 128 MiB is left to the AArch64 task (`targets.md` B5).
- No measurement of compile time or memory was needed or made.
- I compared the words of comment 7808329230 with the RFC's items myself. Two gaps the dispositions do not list are not recorded, the record staying no wider than the coordinator's report:
  - for 6, the comment says "licences, signing and store terms", where the item says "SDK licence, signing …, store and distribution terms"; the dispositions find 6 matching;
  - for 7(b), the words shown do not include "by the first row, with the first target on another OS"; the comment states that clause only after the answers, as what they do not do.

  Whether either needs asking is the coordinator's.
- Left as it stands, outside the findings' fixes: R92-72 notes that 7(a)'s "an external linker allowed where a platform or foreign objects require one" sits uneasily with point 3's "allowed, never mandatory" (l.33). Point 3 rests on 7(a), which the owner has answered as stated, so this revision does not reword it.
- Not checked in this revision:
  - the issues' texts and the † claims;
  - what the owner meant by "Governance", and what the owner was shown on either day beyond the coordinator's reports;
  - ADR-0012 beyond the lines cited;
  - whether `main` has moved since `576d2f4`;
  - #93 beyond its decision 12 and the shared table.

## Review findings and resolution
The findings of the review of `34818d1` (comment 7858084710), each verified against the text before it was changed:

| Finding | Verified | Where it is answered |
| --- | --- | --- |
| R92-70, decision 13's reading wider than comment 7856168873 | True. The comment reads "Governance" as "GOVERNANCE.md's rule as it stands". l.199 read it as "this recommendation" ("when the RFC comes to be accepted") and l.7 as "the recommended answer". #93 at `14399e2` says "as it stands" (l.2, l.107, l.123). This handoff's previous claim that decision 13 is recorded as VTX-012's decision 12 was therefore untrue | RFC l.7 and l.199; this handoff's scope and owner sections; decision 1 above |
| R92-71, the pull request's description untrue of the head | Not this revision's: the description is the coordinator's, who confirmed the finding and rewrites it | the coordinator |
| R92-72, the words shown on 2026-12-17 for 7, 8 and 11 narrower than the items | True. Comment 7808329230's words for 7(a), 7(b), 8 and 11 lack the clauses the dispositions list. The dispositions report the owner's "Yes, all four" on 2026-12-18 | RFC l.7, the preamble (l.181), items 7, 8 and 11 (l.193, l.194, l.197); decision 2 above |
| R92-73, "what rests on each" naming nothing for 4, 5, 8, 9 and 11, nor B4's Android sentence | True for each place. l.121 and l.145 cite decisions 4 and 5, `targets.md` l.225 cites 8, l.21 cites 9, and l.148 cites 11. `targets.md` l.167's Android sentence rests on 7(b). Three more places were found by search | RFC l.183; decision 3 above |

The owner's answers, as the coordinator reports them, and where each is recorded (each item of the RFC's "Owner decision" carries its own):

| Owner decision | Recorded in |
| --- | --- |
| 7, 8 and 11, four clauses answered on 2026-12-18 (comment 7858084710) | RFC, l.7, the preamble (l.181) and items 7, 8 and 11, each with both dates |
| 2 and 4, three clauses answered on 2026-12-18 (comment 7856669498) | RFC, l.7, the preamble and items 2 and 4, each with both dates; the correction of comment 7808329230 in the preamble |
| 13, answered on 2026-12-18 (comment 7856168873) | RFC, l.7, the preamble and item 13, the reading in the comment's words; `targets.md`'s status |
| 1, 3, 5, 6, 9, 10 and 12, answered on 2026-12-17 (comment 7808329230) | As in the previous revision; unchanged |

Earlier findings:
- R92-60 to R92-62 were answered in `6eedd3c`, and the reviewer of `34818d1` found them answered.
- R92-1 to R92-43, R92-50, R92-51, R92-GPT-1 to R92-GPT-5, G9293c-1 to G9293c-7, G9293d-1, G9293d-2 and G9293d-3's part on R4's row, and the reports on `742d70a` and `9be84ff`, were answered in `d0068ae`, `8983a36`, `88938cc`, `fa9923b`, `a2a8ff0` and `56b4d45`.

## Next ready tasks and blockers
Merging as Proposed needs no owner answer, and no Owner decision of VTX-031 waits. Nothing is acted on before acceptance. As the review of `34818d1` lists them, acceptance still needs:
- a specification guardian's report on an exact head, with #93's; there has been none since `7b7e92e`, and the coordinator reports one under way that I have not seen;
- a reviewer agent's approval of the change that accepts it, and the report to the owner;
- pull request #90 decided first, if the owner meant its answer 3 by "Governance".

Owed, each by a reviewed change of its own:
- ADR-0001's status (9);
- `PROJECT.md` l.8 (7(a));
- `ROADMAP.md` (3, 4);
- ADR-0005 l.35, later, with the first target on another OS (7(b)).

Decision 5's figure comes back to the owner before anything is bought.

After acceptance:
- R0, which waits for VTX-011; then R1;
- then R2, after VTX-028, which edits the same trap routine, and R3;
- then R4. R2, R3 and R4 come before v0.2's step 4.

R1 needs `compiler/codegen/mod.rs`, which `compiler/lib.rs` l.30–32 reserves to the coordinator, and R1 and R4 edit `docs/architecture/compiler.md`. Also the coordinator's, after acceptance: the FFI task, from the shared table's row, and VTX-013's entry amended as that table says. The conflict in `orchestration/tasks/README.md` with #93 is the coordinator's, in whichever pull request merges second.

## Owner approval if applicable
Thirteen questions under the RFC's "Owner decision", all answered, as the coordinator reports the sessions:
- 1 to 12 on 2026-12-17, each as recommended;
- on 2026-12-18, three clauses of 2 and 4 and four of 7, 8 and 11, which the questions of 2026-12-17 had left out;
- 13 on 2026-12-18, in the word "Governance", which the coordinator reads as GOVERNANCE.md's rule as it stands.

The answers accept no text.

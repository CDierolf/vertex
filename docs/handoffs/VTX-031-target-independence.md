# Engineering handoff

Task ID: VTX-031
Primary: Claude (implementer agent)
Reviewer: of the change that accepts RFC-0004, a Claude specification guardian agent and a Claude reviewer agent read `3c66ae3`, as the coordinator reports; a same-vendor agent review, answered below by the third round. What later heads have is on the pull request. The reviews of the RFC as Proposed are listed in its header and answered in the tables at the end; none is independent.
Branch: `docs/VTX-031-accept-rfc-0004`. The RFC merged as Proposed from `docs/VTX-031-target-independence`, in pull request #92, as `d5f14ce`.
Base SHA: `50e46b99d7c9d94887d6653f38ed7b7ca2fd3f66`, `main` with pull request #126. The task's first base was `4b95dda`, and the documents were first written on `5f8702b`.
Head SHA: the coordinator is told it; a file cannot name the commit that holds it. The commits of this step, on `50e46b9`:
- `d8848985680ea916ea36e047b5a5b11d5558caae`: the first round;
- `204f39593a63cd9d9d2f1649d5e1278177f92df3`: the second round, on the coordinator's reading of the first;
- `249afc6` and `3c66ae3`: the coordinator's, the pull request's number and the board's entry;
- the third round, on the guardian agent's and the reviewer agent's reading of `3c66ae3`: the commit whose message says so.

Any later commit is in the pull request.

Status: done ("Closing", below). At review: Accepted, in pull request #128: in force when that pull request merges, and not before. That needs, at the exact final head, a specification guardian's report, ChatGPT's formal GitHub review, a reviewer agent's posted approving verdict and the report to the owner (GOVERNANCE.md, "Delegated engineering authority"). Which of them exist is on the pull request, not here.

## Closing
VTX-031 is done. RFC-0004 and `targets.md` are accepted in pull request #128, merged as `3c9bfb551c9315496ed695a21a1d7cfe205704cc` on 2026-12-31 at head `8eb90ed`; its reviews are in the board's entry. The numbers of comments, reviews and runs there are the coordinator's, not read on GitHub by the writer of this section. The header above and the sections below describe each step as it stood at its review.

**What the change that closes the task settles**, documents only:
- **ADR-0001's status line** says that RFC-0004 carries its direction, in the words "After acceptance" below gives. It also names #126 as the pull request that accepted it, because "the pull request that sets this line" would now mean another one. The decision is not touched.
- **RFC-0004 l.2 and `targets.md` l.3** said "in force when that pull request merges, and not before". It has merged, and they say so. Nothing else in either changes.
- **The release gate** (R128-6) is in VTX-036's acceptance, with RFC-0004's own words. What follows it there, that the release's text says which tests of the memory-protection floor exist and which do not yet, is a requirement of VTX-036 and not of RFC-0004 or `targets.md`: the coordinator named it to the owner in the report of 2026-12-25. VTX-011's entry, which R128-6 names too, is not changed: pull request #125 is open on it, and VTX-036 waits for VTX-011.
- **The board and its table**: VTX-031 is done.

**What stays owed**, each by a reviewed change of its own:
- `PROJECT.md` l.8, extended to every target of v0.x (7(a));
- `ROADMAP.md`, for the Linux ARM64 backend at Tier 3 during v0.2 (4) and the order after the refactoring (3);
- ADR-0005 l.35, with the first target on another OS, a time that rests on the coordinator's reading (7(b));
- ADR-0005 l.34, in three parts: for a missing capability, with the first target that lacks one; for memory and the stack, with v0.2's step 4; for the C layout, with the FFI task's RFC;
- spec §6.3's status for a missing signing tool, with the first target whose platform requires a signature;
- the FFI task on the board, from the shared table's row. Its acceptance names the C layout's part of ADR-0005 l.34 (R128-7), which that row does not. It waits for RFC-0001 and RFC-0002 to be accepted;
- R0 to R4 on the board: R0 waits for VTX-011, and the rest follow in the order "After acceptance" gives;
- VTX-013's entry, amended as the shared table says;
- decision 5's figure, which comes back to the owner before anything is bought;
- the rest of what RFC-0004 l.66 lists as specification text needed later, each with the task that needs it, and its passages of `compiler.md`;
- the release gate in VTX-011's entry, the other half of R128-6, once #125 has merged;
- the second build host, and the harness work that keeps the records. Linux x86-64 stays "Tier 1 (provisional)" until both exist, and no task on the board names either as its work.

**Sentences on RFC-0004's status that other open pull requests hold**, not changed here:
- #125, `docs/handoffs/VTX-011-conformance.md`: "RFC-0004, which is Proposed and binds nothing until it is accepted". `main` does not have it.
- RFC-0004 l.7, on `main`, says that RFC-0001 to RFC-0003 are each accepted by a change of its own. #130 accepts them together and corrects it. That is about their status, not RFC-0004's.

I searched `main` at `3c9bfb5` for other sentences that call RFC-0004 or `targets.md` Proposed. Besides ADR-0001's, only records of earlier steps do, in this handoff and VTX-012's, and they stay as records. VTX-017's entry on the board speaks of "the tiers VTX-031 proposes and the owner accepts"; that says how they came about, and stays too. RFC-0003 l.91 has the FFI task wait for "VTX-031's RFC accepted", which is now met; the row is the shared table's and stays as it is.

## The step that accepted RFC-0004
This step puts RFC-0004 forward for acceptance. It is documents only.

The first two rounds changed:
- **RFC-0004**: its status and who accepts it, the sentences on its number, l.33's reading, ADR-0001 as accepted, six moved line numbers, the count of assumptions, the opening of the shared table, what R2 waits for, and what is owed said as owed.
- **`targets.md`**: its status, every moved line number, what ADR-0014 to ADR-0017 added, one new entry, H3, and S11.
- **RFC-0001 to RFC-0003**: the sentences on numbers, and in RFC-0003 the opening of the shared table (l.78). They stay Proposed.

The third round changed:
- **`targets.md`**: the closed list of target-dependent behaviours has the C layout that item 3 already had (l.185); an exception to the memory-protection floor needs the first row, not an ADR (l.213, and RFC l.83); the modulo-256 exit status is marked as proposed (l.189); K2 names the entry point.
- **RFC-0004**: the reviews as they read (l.5); when ADR-0005 l.34 and l.35 are amended, and on whose word (l.17, l.66, l.185); the word "draft" gone where the acceptance would make it untrue (l.147).
- **RFC-0001 to RFC-0003**: "draft" where it meant VTX-031's RFC or both tasks' (RFC-0001 l.187 and l.193, RFC-0002 l.201, RFC-0003 l.7 and l.91).

No answer of the owner changes. What was done for each carried point is under "Next ready tasks and blockers".

## Earlier revisions, merged as Proposed in pull request #92
The commits of `docs/VTX-031-target-independence`, before `main` took them as `d5f14ce`:
- `00c37f7` and `742d70a`: the first draft and the record of its checks;
- `d0068ae`, `8983a36`, `88938cc`, `fa9923b`, `a2a8ff0`, `56b4d45` and `6eedd3c`: the first seven revisions;
- `aedccda` and `beef858`: the eighth revision;
- `78c5586`: the ninth revision;
- the coordinator's commits `073079b`, `fb54c5c`, `9be84ff`, `ac62cf3`, `9759c21`, `7b7e92e`, `70c1867`, `0b6a5fa`, `34818d1`, `a0c6ee2` and `17f9532`: merges of `main`, the last at `576d2f4`, and board changes;
- `d671c49`: the tenth revision;
- `55b2086` and `107d49d`: a board change and a merge of `main` at `f6abea0`;
- `1d27b09` and `c070e87`: the eleventh revision, a merge of `main` at `1061dad` and the renumbering;
- `2cd6e8a`: a board change;
- `704004d`: the twelfth revision;
- `115b047`: a board change; `6475d86` and `ba228cb`: merges of `main`, the last the head that merged.

The task started as a design draft, in parallel with the remaining v0.1 work, by the owner's decision in the coordinator's session of 2026-12-11.

The twelfth revision, `704004d`, one commit on `2cd6e8a`, answered R92-101 of a fresh Claude reviewer agent's same-vendor agent review of `2cd6e8a` (pull request #92, comment 7928482626), as the coordinator's dispositions there direct:
- RFC l.5 lists the reviewer agent's approval of `107d49d` (comment 7914300579) and the guardian agent's report on `107d49d`, for the changes since `34818d1` (comment 7914475689). It also lists the review of `2cd6e8a` itself, as the tenth revision listed the review of `17f9532` (decision 9 below). No other line of the RFC changes, and l.33 does not change now.
- "Acceptance still needs" gains two points of comment 7914475689: l.33's reading marked as this RFC's own (point 3), and this RFC accepted no later than #93's (point 5).
- "Next ready tasks" says the guardian agent has reported on the changes since `34818d1`.

R92-100, on the description, is the coordinator's. `targets.md`, the board and the README do not change.

The eleventh revision, `1d27b09` and `c070e87`, two commits on `107d49d`, numbered the RFC after #93's merge, as the coordinator asked on 2026-12-21:
- **`1d27b09`** merges `main` at `1061dad` (#93) as a merge commit. Its one conflict, in `orchestration/tasks/README.md`, was between two status cells, each side having changed only its own task's row. It keeps VTX-012's row as #93 wrote it (`in_progress`) and VTX-031's as this branch wrote it (`in_progress`). The board merged without a conflict and differs from `main`'s only in VTX-031's object.
- **`c070e87`** renames the RFC with `git mv` from `docs/rfcs/target-independence.md` to `docs/rfcs/0004-target-independence.md`. Its title is RFC-0004. l.7's first sentence, which left the number to the coordinator at merge, now says the coordinator assigned RFC-0004 on 2026-12-21, after RFC-0001 to RFC-0003 merged in pull request #93. `targets.md` l.3 names the new path. Nothing else in either document changes, and the shared table is unchanged ("Other checks").

Left as they were then, for the change that accepts the RFC. This step makes the edits, except as said:
- #93's files, which no commit of this task edits. `docs/rfcs/0001-memory-model.md` l.7, `docs/rfcs/0002-types-aggregates-errors-generics.md` l.7 and `docs/rfcs/0003-v0.2-roadmap.md` l.6 say "VTX-031's RFC is unnumbered". `docs/handoffs/VTX-012-memory-type-rfcs.md` l.178 names the old path, in a `git show` of `6eedd3c`, as history, and stays.
- The shared table's row "RFC numbers" (this RFC's l.150, RFC-0003's l.94) still says "VTX-031's is unnumbered", and its opening (l.134, RFC-0003's l.78) calls this RFC "VTX-031's target-independence RFC". Changing either there would have broken the table's byte-identity with RFC-0003. This step changes the row and the opening in both files.
- RFC l.177, and "Known limitations" below, still said the RFC's number is given to other tasks in the shared table.

The tenth revision, `d671c49`, one commit on `17f9532`, answered R92-90 of the same reviewer agent's same-vendor agent review of `17f9532` (pull request #92, comment 7914057892). The RFC's l.5 now lists the reviews of `a0c6ee2` and `17f9532`, and the guardian's report on `34818d1` with #93's `14399e2`. Nothing else in the RFC or `targets.md` changed.

The ninth revision, `78c5586`, one commit on `a0c6ee2`, answered R92-80 and R92-82 of a Claude reviewer agent's same-vendor agent review of `a0c6ee2` (pull request #92, comment 7913743021):
- l.33 drops the "only" that narrowed Owner decision 7(a), keeps its earlier permission for foreign objects and static libraries, and says why that permission and 7(a) agree (R92-80);
- item 5 records a clause not shown on 2026-12-17, with the coordinator's reading of it (R92-82).

R92-81, on the description and the squash message, is the coordinator's.

The eighth revision, two commits on `34818d1`:
- **`aedccda`** answers R92-70, R92-72 and R92-73 of a Claude reviewer agent's same-vendor agent review of `34818d1` (pull request #92, comment 7858084710). It records the owner's answer of 2026-12-18, as the coordinator reports it in the dispositions of that comment: four clauses of decisions 7, 8 and 11, left out of the questions of 2026-12-17, stand ("Yes, all four").
- **`beef858`** answers the coordinator's report of 2026-12-21 (comment 7913374112; on #93, comment 7913373460). It records:
  - the owner's own answer on decision 13, "Rule on main at acceptance", in place of the coordinator's reading that `aedccda` had put in for R92-70;
  - two clauses of decisions 6 and 7(b), not shown on 2026-12-17, with the coordinator's reading of them;
  - l.17 and l.33 changed for 7(a), l.33 too narrowly (R92-80);
  - the guardian's point on the status when a required signing tool is missing.

The answers accept no text, and those revisions accepted nothing: the RFC and `targets.md` stayed Proposed.

## Scope and acceptance criteria
A design task. No backend, executable writer or runtime for another target is built. The acceptance text of VTX-031 in `orchestration/tasks/board.json` is the definition of done. Each clause is answered in:
- **Measure the compiler as it stands**: `docs/architecture/targets.md` section 1, fifty-nine entries, each with its file and line or its section, every cited line read again at `50e46b9`.
- **The accepted decisions that assume Linux, each named**: `targets.md` section 1a, S1 to S17; the paragraph that opens it says when each was accepted. None was only proposed at `50e46b9`. S1, S2, S14 and S15 name what ADR-0012, ADR-0014, ADR-0016 and ADR-0017 add.
- **Each of issue #84's points, with its disposition**: RFC, "Issue #84, point by point".
- **Decide the boundaries**: `targets.md` sections 2 (B0–B7) and 5. **Propose tiers and what each needs**: RFC, "Tiers of targets and their evidence"; Owner decisions 1, 2 and 10, on which it rests, answered (2 in two parts, on 2026-12-17 and 2026-12-18).
- **Which choices bind VTX-012 and VTX-013**: RFC, "Implementation dependencies", and the table "What this leaves to other tasks", byte-identical to VTX-012's RFC-0003.
- **Weigh the issue's order of work**: RFC, the last row of the issue #84 table (Owner decision 3, answered).
- **The evidence the issue asks for**, with emulation and skips reported: RFC, the tiers, the evidence record and "Conformance tests".
- **Owner-reserved matters** (tiers that promise support, roadmap, SDK licences, signing, distribution, cost): RFC, "Owner decision", thirteen items, all answered, as the coordinator reports the sessions:
  - 1 to 12 as recommended, with 2, 4, 7, 8 and 11 answered in two parts (2026-12-17 and 2026-12-18);
  - three clauses of 5, 6 and 7(b) not asked again, which the report to the owner at acceptance names;
  - 13 by the owner's choice of "Rule on main at acceptance".
- **Issue #86's three boundary points**: RFC, "Issue #86: what belongs to the boundaries".
- **The first refactoring steps**: RFC, R0–R4, with the gate that compares output.

## Specification and ADR references
Read for this step, at `50e46b9`: every line RFC-0004 and `targets.md` cite; spec §5.2 to §6.3 whole; ADR-0001; ADR-0017; ADR-0005, 0009, 0012, 0014, 0015 and 0016 at the lines cited and at what they amend; GOVERNANCE.md, "Delegated engineering authority"; the RFC skill; `orchestration/release-build.sh` and `ci.yml`; and the difference between `5f8702b` and `50e46b9` in the specification and in the non-test sources.

For the revisions before it, as at `0b6a5fa`: the specification's sections 4.4, 5.2–5.4, 6.1–6.3, O7 and O8; ADR-0001, 0004 to 0006 and 0008 to 0012 at the lines the documents cite; `ci.yml`; `compiler.md`; `AGENTS.md`, `PROJECT.md`, `ROADMAP.md`, `PILLARS.md` and `GOVERNANCE.md`.

Read again for `beef858`, at `aedccda`. Since `0b6a5fa` only the task's three files and its board object (`34818d1`, `a0c6ee2`) have changed:
- `PROJECT.md` l.8, for 7(a);
- spec §6.1 l.301 (O2) and l.309;
- spec §6.3's table, l.392–397, and l.413 (C12 and the sentence after it);
- ADR-0006 O6 and O7 (l.58–59);
- ADR-0010 l.40–41, where its answers amend O6 and O7.

Read with `gh api`, read-only: pull request #92's description, for its table of reviews; its comments 7914057892 (the review of `17f9532`, with the dispositions), 7913743021 (the review of `a0c6ee2`, with the dispositions), 7913374112 (the coordinator's report of 2026-12-21), 7858084710 (the review of `34818d1`, with the dispositions), 7856168873, 7856669498 and 7808329230; and #93's comment 7913373460, which quotes the question on "Governance" and its answer whole. Read with `git show`, unchanged:
- VTX-012's RFC-0003 at `14399e2` and `124df8d`, for the shared table only. It is not quoted for decision 12, which #93 is changing the same way.

Issues #84, #86 and #48 were read from the coordinator's copies in earlier revisions, not again; they are design input. The guardian's report on `34818d1` and #93's `14399e2` was posted after `beef858` was written (#93, comment 7913393354, announced on #92 in comment 7913396206). I read it for this commit. Its one point for #92's amendments, "the exit status when a required signing tool is missing", is the one `beef858` took from the coordinator's summary.

## Implementation and files changed
Sizes in bytes, before the eighth revision (`34818d1`), after its commits (`aedccda`, then `beef858`, whose files `a0c6ee2` keeps), after the ninth (`78c5586`, whose files `17f9532` keeps), after the tenth (`d671c49`, whose files `107d49d` keeps), after the eleventh (`c070e87`, whose files `2cd6e8a` keeps), after the twelfth (`704004d`, whose files `d5f14ce` has), at this step's base (`50e46b9`), and after each round of this step (`d8848985`, `204f395`, and the third):

| File | `34818d1` | `aedccda` | `beef858` | `78c5586` | `d671c49` | `c070e87` | `704004d` | `50e46b9` | `d8848985` | `204f395` | Third round |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `docs/architecture/targets.md` | 38,124 | 38,124 | 38,106 | 38,106 | 38,106 | 38,111 | 38,111 | 38,228 | 40,324 | 40,976 | 41,354 |
| `docs/rfcs/0004-target-independence.md` | 44,178 | 46,582 | 49,996 | 50,527 | 50,796 | 50,861 | 51,184 | 51,184 | 52,650 | 52,914 | 53,197 |

The RFC was `docs/rfcs/target-independence.md` until the eleventh revision.

No round of this step changes the RFC's 199 lines, so every line reference to it holds. The first gave `targets.md` one more line, 226: H3 is l.116, and a reference to a line after l.115 made before this step is one line further on.

**This step.** Moved line numbers, all corrected to where the cited text stands at `50e46b9`:

| Where | Cited | Was | Is |
| --- | --- | --- | --- |
| RFC l.66 | spec §6.1; §6.2; §6.3 | l.309, l.301; l.327; l.413 | l.314, l.306; l.332; l.420 |
| RFC l.103 | `runtime.rs` | l.37–38, l.71–83 | l.44–45, l.79–91 |
| l.9 | size of `runtime.rs` | 109 lines | 117 lines |
| S1, S2 | spec §5.2; §6.3 | l.252–256; l.399 | l.252–256, l.260–265; l.404, l.405–406 |
| S3, S4 | spec; ADR-0005 T4, T5 | l.269–271, l.274–277; l.63, l.64 | l.274–276, l.279–282; l.67, l.68 |
| S5 to S8 | spec §6.1 | l.296, l.300–303; l.297; l.298; l.299 | l.301, l.305–308; l.302; l.303; l.304 |
| S9 to S12 | spec | l.327–330; l.288; l.327; l.411–412 | l.332–335; l.293; l.332; l.418–419 |
| S15 | ADR-0012; spec §6.3 | l.175; l.401–407 | l.176; l.408–414 |
| C2, C4 to C7 | `runtime.rs` | l.29–40, l.13–18, l.20–25, l.52–84, l.93–102 | l.36–47, l.13–25, l.27–32, l.60–92, l.101–110 |
| E10 | `end_to_end/mod.rs` | l.32–33 | l.33–34 |
| K7, K9, K10 | the command | l.105; l.255; l.60, l.556 | l.106; l.299; l.59, l.555 |
| H1 | `ci.yml` | l.82 | l.99 |
| l.135, l.136 | ADR-0005; `runtime.rs` | l.70; l.66, l.73, l.88 | l.74; l.74, l.81, l.96 |
| B0, B4 | spec §5.4; `runtime.rs` | l.276; l.29–40 | l.281; l.36–47 |
| §5, l.193 | ADR-0005 | l.77 | l.81 |

Left, because their own words pin them to an old commit: RFC l.101 and `targets.md` l.15 on `fb54c5c`, and `targets.md` l.15 on `5f8702b`. RFC l.101's list of tests is as at `fb54c5c`; since #115 its `grep` also finds `trap_file_size.rs`. All other citations were already right.

**`aedccda`.** In the RFC:
- the header (l.5) lists the review of `34818d1`;
- l.7 names the four clauses of 7, 8 and 11 answered on 2026-12-18 (R92-72);
- the preamble (l.181) says what was left out and quotes "Yes, all four" (R92-72);
- l.183 names the places resting on 4 and 5, 8, 9, 10 and 11, B4's sentence on Android under 7(b), and more under 12, and says nothing outside the list rests on 6 or 13 (R92-73);
- items 7, 8 and 11 (l.193, l.194, l.197) record both days (R92-72);
- l.7 and l.199 also gave decision 13's reading in the words of comment 7856168873 (R92-70). `beef858` replaces that.

**`beef858`.** In the RFC:
- l.7 gives decision 13 as the owner's choice of "Rule on main at acceptance", the review GOVERNANCE.md requires on `main` when the RFC is accepted. It also says two clauses of 6 and 7(b) were not asked again.
- l.199 records both questions on decision 13 and the three answers offered. It quotes the owner's choice whole and says it is the owner's choice between offered answers, not a reading of one word.
- The preamble (l.181) says the same of 13 and names the two clauses of 6 and 7(b), with the coordinator's reading marked as the coordinator's.
- Items 6 and 7 (l.192, l.193) name those clauses. Item 7 is "answered as stated here, except that clause, which rests on the coordinator's reading until that report".
- l.17 makes no external linker mandatory except where a platform or foreign objects require one, as 7(a) has it. l.33 said an external linker is allowed "only" there, which narrowed 7(a) (R92-80, corrected below). l.183's entry for point 3 followed l.33.
- "Specification text needed later" (l.66) lists spec §6.3's table and §6.1 l.309 (O6, O7), and l.301 (O2) if the status is a new one, for the status of a `build` whose required signing tool is missing.
- l.85 points to that list, and l.183 names the amendment under 12.

`targets.md`'s status (l.3) no longer dates the owner's answers, since decision 13's reached the coordinator on 2026-12-21.

**`78c5586`.** In the RFC:
- l.33 drops "only" and keeps the permission it had at `34818d1`: "An external linker is allowed, never mandatory, for foreign objects and static libraries (the FFI RFC)". It adds 7(a)'s clause, "where a platform or foreign objects require one", and says why the two agree: "the compiler never makes one mandatory of itself, but a platform or the objects a program brings may" (R92-80). Its first sentence, that a program using only the system library needs no external linker "unless its platform requires one", is as `beef858` left it.
- l.183's entry for point 3 under 7(a) names "when an external linker is allowed and that the compiler never makes one mandatory of itself" (R92-80).
- Item 5 (l.191) records that the words shown on 2026-12-17 lacked "and nothing else now". The coordinator's reading, that it restricts spending and adds no commitment, is marked as the coordinator's, and the report to the owner at acceptance names it (R92-82).
- The preamble (l.181) and l.7 name three clauses not asked again, of 5, 6 and 7(b) (R92-82).

`targets.md` is unchanged. l.17, l.72 (Alternative 3) and l.193 (item 7) are unchanged, as the coordinator asked for l.17.

**`d671c49`.** In the RFC, l.5 only. It adds the reviews of `a0c6ee2` and `17f9532` to the reviewer agents' approvals with suggestions. It adds the guardian's report on `34818d1` with VTX-012's `14399e2` to the guardian's reports, with where it is posted (pull request #93, comment 7913393354) and its verdict in the words of the description's table (R92-90). l.5 was read against that table (below). In this handoff: this status, the sizes, the checks, and a row for R92-90.

**`c070e87`.** The rename; in the RFC, l.1 and l.7's first sentence; in `targets.md`, l.3's path; in this handoff, its revision's entries, and "the commit that holds this text" of `d671c49` named as `d671c49`.

**`704004d`.** In the RFC, l.5 only: the reviewer agent's approval of `107d49d` and the review of `2cd6e8a` join the reviewer agents' list, and the guardian agent's report on `107d49d` joins the guardian's, with its comment and its verdict after the report's words. In this handoff: that revision's entries, the two points under "Acceptance still needs", the guardian's report under "Next ready tasks", decision 3's last paragraph, `c070e87` named where the eleventh revision's text said "the commit that holds this text", rows for R92-100, R92-101 and the guardian's report, the sizes and the checks.

`d671c49` changed no board file and merged nothing from `main`. The eleventh revision changed no source, specification or decision; of the board and its README it changed only what `1d27b09` brought from `main` and the README row resolved there. Nor did the twelfth, nor does this step, which leaves the board to the coordinator.

## Decisions (accepted vs proposed)
They are accepted with the RFC, when the pull request that accepts it merges. This step's are the tenth, and a reviewer should question them first. The first nine are of the revisions merged in #92.
1. **Decision 13 is the owner's choice, and the coordinator's earlier reading is gone from both documents and this handoff.** Item 13 keeps its recommendation's own words and gives the history: the one word of 2026-12-18 (comment 7856168873), and the question put the same day. It quotes the answer offered and chosen whole, names the two others offered, and says what the choice means for this RFC. It does not quote #93, which is being changed the same way; its RFC-0003 should end up saying the same, which I have not checked. The answer reached the coordinator on 2026-12-21; I write that date as the coordinator gives it, not as the date of the owner's answer, which the report does not give.
2. **The clauses of 5, 6 and 7(b)** are recorded in items 5, 6 and 7, the preamble and l.7, each with the coordinator's reading marked "the coordinator's reading, not the owner's", and with the report at acceptance that names them. Item 5's note is worded as item 6's, quoting what the words of 2026-12-17 did say ("is paid for when that backend starts, with no purchase before the owner approves a figure"). Item 7 no longer says it is answered as stated without exception; items 5 and 6 never said so.
3. **l.33 follows 7(a) without narrowing it.** 7(a) is answered as stated, so the sentences that rest on it follow it:
   - l.33 keeps its permission of `34818d1` for foreign objects and static libraries and adds 7(a)'s clause, with no "only". Nothing in it forbids an optional external linker, and when one may be used is left to the FFI RFC, as the shared table's FFI row leaves it.
   - l.17 ("Why") makes no external linker mandatory except where a platform or foreign objects require one. A grep for "mandatory" found its earlier "no external backend or linker is made mandatory", and the review of `a0c6ee2` found it right.

   The clause that says why "never mandatory" and 7(a)'s exception agree ("the compiler never makes one mandatory of itself, but a platform or the objects a program brings may") is this RFC's reading of its own words, not the owner's. The guardian agent's report on the changes since `34818d1` weighed it (comment 7914475689, point 3): l.33 says no more than 7(a), but its colon credits the reading to 7(a), and marking it as this RFC's own was carried to acceptance. l.33 now marks it. Alternative 3 (l.72) and `targets.md` §5 (l.211) already agreed with 7(a). Neither document claims that any candidate platform requires a linker.
4. **The guardian's point, and an ambiguity left open.** The status is decided by spec §6.3's table (O6) and by §6.1 l.314 (O7), which give `build` 2 or 3 for what fails after checking, and §6.1 l.306 (O2) lists statuses 1, 2 and 3 for removing the temporary file. None names a missing signing tool. O7 rules out 1, and the table gives 0 only for an output written.

   Spec §6.3 l.420 might already cover the case, in two ways. C12 excludes 0 and 1 when the compiler cannot have the processes it starts. The sentence after it gives 2 for "any other failure … to write the output that the operating system reports". The RFC says that whether either covers the case is for the change to say. It does not choose a status.
5. **`targets.md` l.3** drops the dates rather than adding 2026-12-21, so that it stays true whatever the RFC records.
6. From `aedccda`:
   - R92-73 was answered by adding places, not by narrowing "each": the reviewer's places, and three found by searching for "Owner decision" and each decision's subject words (l.45 under 10; l.33 and l.85 under 12).
   - Not added, because each would read the same whatever the answer had been: l.177; `targets.md` §2's diagram; S11, S16 and Alternative 1 on ADR-0001; "Tiers"'s list of the SDK and signing; the order row's "plus signing".
   - The header names the review of `34818d1`.
7. Kept from earlier revisions: every branch or call that leaves its function is a relocation; veneers at the end of the function; no load-address relocations on Linux; the floor; the stack rule.
8. The eleventh revision's:
   - l.7's new sentence is the coordinator's instruction stated as a fact, in this RFC's words: "The coordinator assigned the number, RFC-0004, on 2026-12-21, after RFC-0001 to RFC-0003 merged in pull request #93."
   - The shared table's "RFC numbers" row and its opening, RFC l.177 and "Known limitations" keep their wording (the list at the top), so that the table stays byte-identical and nothing changes beyond the number and the references.
   - `targets.md` l.3 changes its path only and does not add the number.
   - VTX-031's board object was left naming `d671c49`; the board entry is the coordinator's, and `2cd6e8a` changed it.
9. The twelfth revision's:
   - **l.5 lists the review of `2cd6e8a` too**, which the coordinator's instruction did not name. The tenth revision listed the review of the head it was made on (`17f9532`), and the reviewer of `107d49d` found R92-90 closed with it; leaving it out would make this handoff's "Reviewer" line untrue. The coordinator may strike it.
   - l.5 paraphrases the guardian's verdict on `107d49d`, "Merging `107d49d` as Proposed: ROUTINE. Later acceptance: RFC NEEDED", as "routine to merge as Proposed; for acceptance, the RFC procedure", with points 3 and 5, and the review of `107d49d` as "approved", its verdict, not "approved with suggestions".
   - The l.33 point quotes the wording comment 7914475689 proposes, and l.33 itself was unchanged, as the coordinator asked.
10. This step's:
   - **The count is 59, of which 21 are about the compiler's own host.** It was 58 and 20. It counts the numbered rows of `targets.md` section 1, except I1, which is a note: 17 S, 5 D, 2 F, 12 C, 10 E, 10 K and 3 H. Host only are S5, S7 to S9, S13 to S15, F1, F2, C12, K2 to K10, H2 and H3. An entry is one matter with every place that states it. So ADR-0017's S1 to S9 join S15, V1 joins S2 and Y1 stays in S1 and C4, and none is a new entry. The release recipe is a matter no entry had, so it is H3. Counting S1 to S9 one by one would have given 68 and 30. The count stands in `targets.md` (table and section 6), RFC l.17 and here.
   - **The shared table's opening** (RFC-0004 l.134, RFC-0003 l.78) said "All of it is proposed", which acceptance would make untrue. It now says that each part has the status of the RFC it comes from and binds only once that RFC is accepted, and that what both sides say, or give to another task, binds each side only by its own RFC. So RFC-0004's acceptance binds nothing on VTX-012's side. It is true before and after RFC-0001 to RFC-0003 are accepted. The coordinator widened this task's paths by that one paragraph of RFC-0003 (second round). "VTX-031's target-independence RFC" stays, since it stays true; "the two drafts" became "the two tasks' RFCs".
   - **The RFC says what accepting it does not accept**: RFC-0001 to RFC-0003, which it and `targets.md` cite. What is cited of them binds only once they are accepted.
   - **Item 9 of the RFC's "Owner decision"** says "was still Proposed when this was put to the owner". Its recommendation and the owner's answer are word for word as they were.
   - **What is owed is written as owed.** Both documents were read for a change that the RFC only owes and that is written as made. Five places were found and changed, none in what it decides: `targets.md` section 4 item 1 and l.135, on ADR-0005 l.34; RFC l.66, that RFC-0002 "amends" ADR-0005 l.34, where it lists an amendment for v0.2's step 4; RFC l.72, on `PROJECT.md` l.8; and RFC l.185, whose list of what is owed left out ADR-0005 l.34 and now points to where it is.
   - **What each R step waits for** was checked against the board at `50e46b9`: R0 for VTX-011, which is not done; R1 for R0; R3 for R1; R4 for R2 and R3. R2 waited for VTX-028 too, which is done, and now waits for R1 alone.
   - **S11** said that only l.332, S1 and S3 imply Linux. The whole specification was searched for Linux and for names of systems, calls, signals, limits, flags and paths. It names Linux on two lines, l.281 and l.332. S11 now gives both, and the names that only point to Linux. `O_ASYNC` (l.264) is left out of its list, since I am not sure that POSIX lacks it.
   - **The closed list of `targets.md` section 4 item 1** left out the C layout of a type declared C-compatible, which item 3 and RFC l.118 make target-dependent. The third round adds it. The other sentences on the list are RFC l.31 and l.66, which point to it, and RFC l.56. Everything else that the two documents call target-dependent was held against it: threads and the scheduler's modes are capabilities (RFC l.129); a native handle is behind an opaque type (RFC l.120); the stack's size and the guard region show only as the depth of the stack; a type whose range is a target fact would join the list, and v0.2 has none. One is left out on purpose, the exit status where a status is not 8 bits or does not exist, which RFC l.23 leaves to open question 1. Item 5 now says so.
   - **Which record a change needs.** `targets.md` l.213 let an ADR make an exception to the memory-protection floor. That is a security boundary, so it is the first row's (`AGENTS.md`, "Architecture governance"). RFC l.83 named no row and now names the first. The other sentences that name a record were read and left: `targets.md` l.222 and RFC l.90 give Linux x86-64's move to a position-independent executable to an ADR, which I take for right, since it changes neither the language nor the floor; `targets.md` l.222 leaves control-flow marks to "their own decision" and names no row; and `targets.md` l.166 has "VTX-012 or VTX-013" accept a reason for a second convention, where RFC l.64 says "an accepted record".
   - **When ADR-0005 is amended.** l.35: Owner decision 7(b) gives the amendment, and its time rests on the coordinator's reading (RFC l.193). RFC l.66 and l.185 now say so, and l.17 no longer reads as if the owner had set the time. l.34: "with the first target that has one of these exceptions" was wrong, since every target has a stack and memory limits. Each part now has its own time: a capability, with the first target that lacks one; memory and the stack, with v0.2's step 4, as RFC-0002 l.183 lists it; the C layout, with the FFI task's RFC, whose scope the shared table gives as "C-compatible types and their layout".
   - **"Draft".** RFC-0002 l.144 keeps "this RFC's first draft", which is RFC-0002's own history. RFC l.198 keeps "the draft" too: it is inside the question of Owner decision 12, which stays as it stood when it was answered. The third round had changed it, and the coordinator's commit after that round put it back, so the one of the 133 changes that expects it (below) no longer applies.
   - **Seen and left:** RFC l.158 asks that the same program give the same status on every target of a tier, with no word on open question 1; and nothing says when a limit on resources other than memory and the stack is written into ADR-0005 l.34.

## Exact test commands and observed results
**This step.** The scripts and their outputs are in `/tmp/claude-1000/s/630872455659/scratchpad/acc031/`, not committed. Each is run with `python3 -I <script> <worktree>`.

Written before any file was edited:
- `EXPECTED.md`, the list of changes: each line, the words it has and the words it should have. `expect_accept.py` holds the list and checks it, with things that must hold before and after. In the first round it had 78 changes (kept as `expect_accept_r1.py`): on `50e46b9` all 78 failed and all 14 held. Of the 68 changes that replace words, all 68 old wordings stood on the line named, so they failed for that reason.
- For the second round it was extended before any edit to 102 changes: 24 new, and the first round's on S11 corrected, since its wording is what the second round replaces (kept as `expect_accept_r2.py`). On `d8848985` those 25 failed and the other 77 passed. The 14 old wordings of the second round stood on the lines named.
- For the third round it was extended before any edit to 133 changes: 31 new, and two earlier ones corrected, whose wording the third round replaces (RFC l.5 and l.66). It expects #128 for the number, and that the board changes in nothing but VTX-031's base, branch and head. On `3c66ae3` those 33 failed and the other 100 passed. The 20 old wordings of the third round stood on the lines named. One of the 33 was corrected after the edit: it looked for the second round's SHA on the line that begins "Head SHA", and it stands in the list under that line. Run again on `3c66ae3`, the corrected one fails there too.
- `anchors.py`, every citation of a line in RFC-0004 and `targets.md`, against words expected on the first and the last line it names, chosen by reading the sources. On `50e46b9`, 39 of 174 fail.

On `204f395`, all 102 changes passed, the 14 things that must hold held, and all 193 citations passed. After the third round, all 133 changes pass, the 16 things hold, and all 193 citations pass. Outputs: `expect-base.txt`, `expect-r2-d8848985.txt`, `expect-204f395.txt`, `expect-r3-3c66ae3.txt` and `expect-head.txt`, the last of the third round; `anchors-base.txt` and `anchors-head.txt`.

- The script that finds which file a citation means was corrected twice after the edit: it did not know `.sh` files, and it took a record named alone in brackets for the file. Its result on `50e46b9` is the same as before the correction.
- `second.py`, written after the edit, finds the new line numbers another way, by following each cited line from `576d2f4` to `50e46b9`: 38 moved and are cited where they went, 132 are where they were, none differs. The text of the other four (RFC l.66's C12, S1, C4, C7) changed itself; those were read by hand.
- The shared table is the same bytes in RFC-0003 and RFC-0004. At `204f395`: 5,847 bytes, 20 lines, sha256 `7b8e065b0ffdbff8a42ca90a58ad31db215c9a580eaed9235ad63a5b3af60e4c`. After the third round: 5,852 bytes, 20 lines, sha256 `7d90262b0825866ddba4ce7f7e93b290741f11c3bb9f348488b48d8ce3c4a49c`. Only its opening and its rows "RFC numbers" and "FFI" differ from the base's.
- `orchestration/check_board.py` and `orchestration/check_harness.py` pass. `orchestration/checks.sh` was not run by the implementer; the coordinator runs it.

**The revisions merged in #92.** Checks of the text, written before the text was changed, kept in the session's scratchpad and not committed. Each is run with `/usr/bin/python3 -I <script> <worktree>`.

**`expect.py`, for `aedccda`** (`/tmp/claude-1000/s/865087455363/scratchpad/tools031/expect.py`): 39 checks.
- On `34818d1`'s text, 32 failed. Three checks were themselves wrong and were corrected:
  - the line count, before any text changed;
  - item 7 matched Alternative 7;
  - one check was case-sensitive.
- One sentence of the handoff quoted the phrases a check refuses, and was reworded.
- On `aedccda`, all 39 pass.
- Run again on `beef858` and on `d671c49`, it fails four checks, as `beef858` means it to: the three on decision 13's reading, and the one that `targets.md` is unchanged.

**`expect2.py`, for `beef858`** (`/tmp/claude-1000/s/865087455363/scratchpad/tools031/expect2.py`): 37 checks.
- **Invariants:** the shared table's bytes and hash; the RFC's 199 lines and `targets.md`'s 225.
- **Decision 13:** the coordinator's earlier reading in none of the three files; the choice at l.7 and l.199, with both comments and "not a reading of one word"; the preamble citing 2026-12-21; `targets.md` l.3 with no dates.
- **6 and 7(b):** each clause in its item's answer, marked as the coordinator's reading, with the report at acceptance; both named in the preamble.
- **The linker:** "never mandatory" gone from l.33 and l.183, and 7(a)'s exception at l.17 and l.33.
- **The status:** spec §6.3, O6 and O7 at l.66, and l.85 pointing to it.
- **This handoff:** a row for each finding, and the sizes.

Results:
- On `aedccda`'s text, 28 failed. The nine that passed were the four invariants, the absence of the old reading from `targets.md`, l.199 being item 13, the existing R92-70 row and the two old sizes.
- One check was wrong. It looked for "signing tool" at l.66, which says "the tool that makes a required signature is missing", as l.85 does. It was corrected after the text was written.
- On `beef858`, all 37 pass.
- Run again on `d671c49`, it fails one check, "l.33 no longer says 'never mandatory'", which R92-80 reverses on purpose.

**`expect3.py`, for `78c5586`** (`/tmp/claude-1000/s/865087455363/scratchpad/tools031/expect3.py`): 25 checks, run with a third argument, the RFC at `a0c6ee2` (`git show a0c6ee2:docs/rfcs/target-independence.md`).
- **Invariants:** the shared table's bytes and hash; the RFC's 199 lines; `targets.md` unchanged at 38,106 bytes; l.17, l.72 and l.193 unchanged from `a0c6ee2`.
- **R92-80:**
  - "allowed only where" nowhere in the RFC;
  - l.33 keeps "allowed, never mandatory, for foreign objects and static libraries", names 7(a)'s clause and says why the two agree;
  - l.183 has no "only where" and still names point 3.
- **R92-82:** item 5's answer names "and nothing else now" as not shown in comment 7808329230. It marks the reading as the coordinator's, not the owner's, says the clause restricts spending, and names the report at acceptance and comment 7913743021. The preamble and l.7 name 5, 6 and 7(b).
- **This handoff:** rows for R92-80 to R92-82; no claim that l.17 or l.33 allow a linker "only" where required; the clauses of 5, 6 and 7(b); the RFC's size.

Results:
- On `a0c6ee2`'s text, 15 failed. The ten that passed were the seven invariants, l.33 already naming 7(a)'s clause, l.183 naming point 3, and the handoff's old size.
- After the RFC was edited, only this handoff's six checks failed.
- On `78c5586`, all 25 pass, and again on `d671c49`.

**`expect4.py`, for `d671c49`** (`/tmp/claude-1000/s/865087455363/scratchpad/tools031/expect4.py`): 23 checks. It takes two more arguments, the RFC at `17f9532` and pull request #92's description (`gh api repos/CDierolf/vertex/pulls/92 --jq .body`). It checks:
- the shared table, the RFC's 199 lines, and `targets.md` unchanged at 38,106 bytes;
- that every RFC line but l.5 is as at `17f9532`;
- that l.5 lists `a0c6ee2` and `17f9532` among the approvals, and the guardian's report on `34818d1` with `14399e2` and its comment;
- for each of the description's 15 rows of reviews, that its head appears in the matching part of l.5 (reviewer agents, guardian, or ChatGPT);
- a row for R92-90 here, and the RFC's size.

Results:
- On `17f9532`'s text, 5 failed: the two missing entries, the two description rows they correspond to, and the R92-90 row.
- After the edit: all 23 pass.
- The description's table does not yet list the review of `17f9532`, which is newer than it. It does not list ChatGPT's re-review of `ac62cf3` either, which l.5 lists, so l.5 is the longer of the two.

**`expect_renum.py`, for `c070e87`** (`/tmp/claude-1000/s/865087455363/scratchpad/renum031/expect_renum.py`): 27 checks, written after `1d27b09` and before the rename. It checks:
- **The rename:** the old path gone, the new one present, 199 lines; l.1 the RFC-0004 title; l.7's new first sentence, with the rest of l.7 and every other line as at `107d49d`; no "RFC-NNNN" and no old path in the RFC.
- **The table:** 5,522 bytes and the sha256 below, in this RFC and in RFC-0003.
- **`targets.md`:** only l.3 changed, and only by the path; no old path.
- **Outside VTX-031's files:** #93's four files as on `main`; nothing but VTX-031's five files differs from `main`; the board and README as `1d27b09` left them.
- **This handoff:** RFC-0004, the new path, `1d27b09`, `1061dad` and the hash named; the sizes row under the new path; the old path only as history; `d671c49` named where its text said "the commit that holds this text"; #93's four files listed; the README conflict no longer left open.

Results:
- The first run stopped at an index error on the absent file. The script was changed to fail on it instead.
- On `1d27b09`'s tree, before any edit, 7 of 27 passed.
- Two checks were themselves wrong:
  - the board was compared with `107d49d`, before the merge brought `main`'s board in. It was compared with `1d27b09` instead, before any edit, and 8 then passed: the five invariants, the table's hash already in this handoff, and two checks of the RFC that pass on an absent file;
  - one refused the heading "The commit that holds this text" anywhere in this handoff, which the handoff's own convention reuses for `c070e87`. It was narrowed, after this handoff was edited, to the places where `d671c49`'s text used it.
- After the RFC and `targets.md` were edited, 20 passed and the handoff's seven failed. On `c070e87`, all 27 pass.

**`expect_r101.py`, for `704004d`** (`/tmp/claude-1000/s/865087455363/scratchpad/renum031/expect_r101.py`): 25 checks, written on `2cd6e8a` before any edit. It checks:
- **The RFC:** 199 lines; every line but l.5 as at `2cd6e8a`, l.33 included; l.5 changed, keeping every SHA and comment number it had; in its reviewer agents' part `107d49d` (approved, comment 7914300579) and `2cd6e8a` (approved with suggestions, comment 7928482626); in its guardian part `107d49d` with comment 7914475689 and "routine"; its ChatGPT part unchanged.
- **The table:** 5,522 bytes and the sha256 below, byte-identical to RFC-0003's.
- **Nothing else:** `targets.md`, the board and the README as at `2cd6e8a`; #93's four files as on `main`; nothing but the RFC and this handoff differs from `2cd6e8a`.
- **This handoff:** under "Acceptance still needs", one point on l.33 citing comment 7914475689 and naming `c070e87`, and one on the order citing it and #93, with the two earlier points kept; the guardian's "reports next" gone, and "Next ready tasks" giving its report, routine, with comment 7914475689; rows for R92-100 and R92-101; the twelfth revision on `2cd6e8a`; `c070e87` named where the eleventh's text said "the commit that holds this text"; both commits in the header's list; the sizes with a `c070e87` column and the RFC's size now.

Results:
- On `2cd6e8a`, before any edit, 10 of 25 passed, the ten that hold before and after: the RFC's lines, l.5's old SHAs and ChatGPT part, the table twice, the unchanged files, and the two earlier points under "Acceptance still needs".
- No check was corrected. On `704004d`, all 25 pass.

Other checks of those revisions:
- The shared table, from its heading to the next heading, extracted with `/usr/bin/python3 -I`: 5,522 bytes and 20 lines, sha256 `4dc28ed66ccd64adb4a08772b7c21d64c284068c64af50fac1a51e3dc314dcb8`. This is the same as at `14399e2` and `124df8d`, and unchanged by any commit from `34818d1` to `704004d`, whose changes lie in l.1, l.5, l.7, l.17, l.33, l.66, l.85, l.181, l.183, l.191–194, l.197 and l.199, outside the table (l.133–151); `78c5586`'s lie in l.7, l.33, l.181, l.183 and l.191, `d671c49`'s in l.5 alone, `c070e87`'s in l.1 and l.7, and `704004d`'s in l.5 alone. On `c070e87`, and again on `704004d`, the table is the same in `docs/rfcs/0004-target-independence.md` and in `main`'s `docs/rfcs/0003-v0.2-roadmap.md` at `1061dad` (l.77–96), as VTX-012's handoff (l.178) records it.
- The merge, checked with `/usr/bin/python3 -I` on its resolved tree before `1d27b09` was committed: the board's top-level fields and task order are `main`'s, and only VTX-031's object differs from `main`'s, equal to `107d49d`'s. `git diff 1061dad` of the README shows VTX-031's row alone.
- `grep` for the coordinator's earlier reading of decision 13 in the RFC, `targets.md` and this handoff finds nothing.
- `orchestration/checks.sh`: on `aedccda`, `beef858`, `78c5586` and `c070e87` it passed all nine checks.

## Skipped tests and why
None was skipped by choice. The task builds nothing, so it has no tests of its own. "Expectations written before the implementation" applies only as the scripts of checks described in the section above.

## Correctness/security review notes
- Every statement about a platform, a format or an ABI that comes from the author's knowledge is marked † and was not checked in this repository. This step adds these, on which names POSIX has: it lacks `epoll_create1` (K2) and `rt_sigprocmask`, `exit_group`, `O_PATH`, `LD_PRELOAD` and `/proc/self/fd/2` (S11), and it has `RLIMIT_NOFILE` and `ENFILE` (S11). The first draft of K2 called `epoll_create1` Linux's alone, which the coordinator found false: illumos has it.
- Found while measuring, and reported, not fixed: the specification never names the CPU or the format `build` writes (S11); ADR-0001 was Proposed while v0.1 rested on it (S16), which pull request #126 changed; frames up to 2 GiB have no stack probe (C11), which v0.2's step 3 closes.

## Known limitations and outstanding questions
- The RFC's five open questions; the library trap and `Bool` at a C boundary are in the shared table.
- Whether an AArch64 function with its veneers can exceed 128 MiB is left to the AArch64 task (`targets.md` B5).
- Whether spec §6.3 l.420 already gives a status to a `build` whose signing tool is missing is left to the change that l.66 lists (decision 4 above).
- No measurement of compile time or memory was needed or made.
- Not checked in this step:
  - GitHub itself. The coordinator checked on GitHub that comments 7914300579, 7928482626, 7928716896, 7957413706, 7959521466, 7928691593 and 7914475689 and reviews 6465084183 and 6309782835 exist and name the heads RFC l.5 gives. It first reported that all of them are what l.5 said, which was wrong of one: comment 7928716896, on `115b047`, reads "APPROVED WITH NONBLOCKING SUGGESTIONS", where l.5 said "approved" (R128-1). It has since read ChatGPT's approvals as Proposed only that l.5 left out, reviews 6450316424 of `115b047` and 6463530588 of `6475d86`. l.5 now has all three;
  - the issues' texts and the † claims;
  - what the owner saw or meant beyond the coordinator's reports;
  - ADR-0017's own evidence for its S1 to S9, which `targets.md` cites and does not repeat;
  - whether other sources than the ones read hold a new assumption: the whole search of the first revision was not made again.

## Review findings and resolution
Each finding was verified against the text before it was changed.

| Finding | Verified | Where it is answered |
| --- | --- | --- |
| C92-1, S14's citation of ADR-0012 l.886 moved | True when it was recorded. Pull request #124 has since rewritten S14, which now names its records and cites no line of them | Nothing left to change |
| R92-M1, citations moved by #111, #113, #115 and #116; C4 and the trap prelude silent on SIGXFSZ | True for each. The numbers are those of `50e46b9`, not the finding's where `main` moved again | RFC l.66, l.103; `targets.md` l.9, S12, S15, C4, B4, l.199; decision 4 above |
| R92-M2, citations moved by #117; S1 on SIGXFSZ; S14's "Until VTX-026's implementing step merges"; S14, S15 and K2 to be read again after VTX-035 | True, but S14's two points, which #124 had answered | `targets.md` S1, S3, S4, l.135, l.193; S14, S15 and K2 |
| Guardian, on pull request #119 at `485db14`: S15 lacks what the entry point assumes, ADR-0017's S1 to S9 | True: S15 named W4's start alone | `targets.md` S15 |
| R126-2, what #126 makes stale is not in the repository | True: RFC l.185, l.195 and this handoff spoke of ADR-0001 as owed or Proposed, and `targets.md` l.121 counted a Proposed record | RFC l.185, l.195; `targets.md` l.122; the owed list below |
| Guardian, on `3c66ae3`, A: the closed list of section 4 item 1 lacks the C layout | True: item 3 and RFC l.118 make it target-dependent | `targets.md` l.185; decision 10 above |
| Guardian, on `3c66ae3`, B: an ADR may not make an exception to the memory-protection floor | True: it is a security boundary, the first row's | `targets.md` l.213; RFC l.83 |
| Guardian, on `3c66ae3`, C: modulo 256 stated as decided | True: RFC l.23 and l.171 leave it open | `targets.md` l.189 |
| Guardian, on `3c66ae3`, D: RFC l.66 gives Owner decision 7(b) a time that l.193 calls the coordinator's reading | True, of l.185 as well; l.17 could be read so | RFC l.17, l.66, l.185 |
| R128-1, RFC l.5's verdict on `115b047`, and two approvals of ChatGPT's left out | True, as the coordinator read them on GitHub | RFC l.5; "Known limitations" above |
| R128-2, the time of ADR-0005 l.34's amendment | True: every target has a stack and memory limits | `targets.md` l.185; RFC l.66; the owed list below |
| R128-3, sentences of this handoff that describe `204f395` as the head | True of each | The header, the sizes, the checks, the list below |
| R128-4, "draft" left where RFC-0004 is accepted | True, but of RFC-0002 l.144, which means its own first draft | RFC-0001 l.187, l.193; RFC-0002 l.201; RFC-0003 l.7, l.91; RFC l.147; l.198 is kept, as a question already answered |
| R128-5, K2 names the start alone for `epoll_create1` | True: the entry point calls it by number, 291 (`xfsz/src/lib.rs` l.442) | `targets.md` K2 |
| The coordinator's reading of `d8848985`, six points: K2's false claim on `epoll_create1`; "All of it is proposed"; R2 waiting for VTX-028; amendments that are owed written as made; S11 without S4; RFC l.7 not to grow | True for each. l.7 is shorter than on `d8848985` | `targets.md` K2, S11, l.135, section 4 item 1; RFC l.7, l.66, l.72, l.109, l.134, l.185; RFC-0003 l.78; decision 10 above |
| R92-70, decision 13's reading wider than comment 7856168873 | True at `34818d1`: l.199 read "Governance" as the recommendation's words, and l.7 read it as "the recommended answer". `aedccda` put in the comment's own reading. The owner's answer of comment 7913374112 has since replaced that reading | RFC l.7 and l.199, as the next row says |
| Owner decision 13, the owner's choice (comment 7913374112; #93, comment 7913373460) | True: the question as put and the answer, "Rule on main at acceptance", are quoted whole in #93's comment; #92's replaces the coordinator's reading with it | RFC l.7, l.181 and l.199; `targets.md` l.3; this handoff throughout; decision 1 above |
| R92-71, the pull request's description untrue of the head | Not this revision's: the description is the coordinator's | the coordinator |
| R92-72, the words shown on 2026-12-17 for 7, 8 and 11 narrower than the items | True: comment 7808329230's words lack the clauses the dispositions list; the dispositions report "Yes, all four" | RFC l.7, l.181, items 7, 8 and 11 (`aedccda`) |
| 6 and 7(b), two more clauses not shown on 2026-12-17 (found in `aedccda`, comment 7913374112) | True: comment 7808329230 says "licences, signing and store terms", with no "distribution". Its words for 7(b) lack "by the first row, with the first target on another OS", whose second half the comment gives only under "What these answers do not do" | RFC l.7, l.181, items 6 and 7 (l.192, l.193); decision 2 above |
| l.33 against 7(a) as answered (R92-72's note) | True: l.33 said an external linker is "allowed, never mandatory", where 7(a) allows one "where a platform or foreign objects require one", which is mandatory there. l.17 said the same, found by grep | RFC l.17 and l.33 (`beef858`), l.33 corrected for R92-80 (next row); decision 3 above |
| R92-80, l.33's "only" narrower than 7(a) | True: `beef858`'s l.33 allowed an external linker "only where a platform or foreign objects require one". 7(a) (l.193) and Alternative 3 (l.72) have no "only". It dropped the permission for foreign objects and static libraries and narrowed what the shared table's FFI row leaves to the FFI RFC | RFC l.33 and l.183; decision 3 above |
| R92-81, the description, and the squash message that would take `aedccda`'s replaced reading | The coordinator's: the description is fixed, and the squash title and message are passed at merge, written from the head that merges (comment 7913743021) | the coordinator |
| R92-90, l.5 listing reviews only up to `34818d1` and the guardian's reports only up to `7b7e92e` | True: l.5 at `17f9532` lacked the review of `a0c6ee2` and the guardian's report on `34818d1` with #93's `14399e2`, both in the description's table of reviews. The review of `17f9532` itself is added too | RFC l.5 |
| R92-82, item 5's "and nothing else now" not in the words shown | True: comment 7808329230 has "paid for when that backend starts, with no purchase before the owner approves a figure", and no "and nothing else now" | RFC l.7, l.181 and item 5 (l.191); decision 2 above |
| R92-73, "what rests on each" naming nothing for 4, 5, 8, 9 and 11, nor B4's Android sentence | True for each place; three more found by search | RFC l.183 (`aedccda`) |
| Guardian, on `34818d1` with #93's `14399e2` (#93, comment 7913393354, l.20): the list of amendments lacks the status when a required signing tool is missing | True: l.66 listed no change of spec §6.3, and no accepted text names the case (decision 4 above) | RFC l.66, l.85 and l.183 |
| Guardian, on `107d49d` (comment 7914475689): routine to merge as Proposed; point 3, l.33's reading not marked as the RFC's own; point 5, this RFC accepted no later than #93's | True: l.33's colon (": the compiler never makes one mandatory of itself") credits the reading to 7(a). #93's RFC-0001 (l.103, l.119) and RFC-0003 (l.26, l.38, l.92) cite B0, B2 and decision 11 | RFC l.5 and l.33; decision 3 above; the two points below |
| R92-100, the pull request's description untrue of `2cd6e8a` (comment 7928482626) | Not this revision's: the description is the coordinator's | the coordinator |
| R92-101, what the guardian's report on `107d49d` carries to acceptance not in the repository; its disposition on l.33 unmet; this handoff's "reports next" stale; RFC l.5 without the review and the report on `107d49d` (comment 7928482626) | True at `2cd6e8a`: `c070e87` changed only RFC l.1 and l.7, as the coordinator's brief asked, against the disposition under comment 7914475689; "Acceptance still needs" lacked points 3 and 5; the guardian sentence said "reports next"; l.5 ended at `17f9532` and the report on `34818d1` | RFC l.5; "Next ready tasks"; decision 9 above |

The owner's answers, as the coordinator reports them, and where each is recorded (each item of the RFC's "Owner decision" carries its own):

| Owner decision | Recorded in |
| --- | --- |
| 13, "Governance" on 2026-12-18 (comment 7856168873), then the choice of "Rule on main at acceptance", which reached the coordinator on 2026-12-21 (comment 7913374112) | RFC l.7, the preamble (l.181) and item 13; `targets.md`'s status |
| 5, 6 and 7(b), a clause each not shown on 2026-12-17 and not asked again; the coordinator's reading of them (comments 7913374112 and 7913743021) | RFC l.7, the preamble and items 5, 6 and 7 |
| 7, 8 and 11, four clauses answered on 2026-12-18 (comment 7858084710) | RFC l.7, the preamble and items 7, 8 and 11, each with both dates |
| 2 and 4, three clauses answered on 2026-12-18 (comment 7856669498) | RFC l.7, the preamble and items 2 and 4, each with both dates; the correction of comment 7808329230 in the preamble |
| 1, 3, 9, 10 and 12, answered on 2026-12-17 (comment 7808329230) | As in earlier revisions; unchanged |

Earlier findings:
- R92-90 was answered in `d671c49`, and the reviewer of `107d49d` found it closed (comment 7914300579).
- R92-80 and R92-82 were answered in `78c5586`, and the reviewer of `17f9532` found them closed, with R92-81.
- R92-70, R92-72 and R92-73 were answered in `aedccda` and `beef858`, and the reviewer of `a0c6ee2` found them closed. The reviewer also found the signing-tool amendment true against the specification.
- R92-60 to R92-62 were answered in `6eedd3c`, and the reviewer of `34818d1` found them answered.
- R92-1 to R92-43, R92-50, R92-51, R92-GPT-1 to R92-GPT-5, G9293c-1 to G9293c-7, G9293d-1, G9293d-2 and G9293d-3's part on R4's row, and the reports on `742d70a` and `9be84ff`, were answered in `d0068ae`, `8983a36`, `88938cc`, `fa9923b`, `a2a8ff0` and `56b4d45`.

## Next ready tasks and blockers
What acceptance still needed (the list "Acceptance still needs" of earlier revisions, and what was carried to it since), and what was done:
- **The review GOVERNANCE.md requires on `main` at that time (decision 13).** Read again at `50e46b9`, where pull request #90 (`cc4eae2`) has changed it. RFC l.7 now says it as GOVERNANCE.md does: a specification guardian's report, both vendors' approval of the exact final head, and the report to the owner. The reviews themselves are on the pull request.
- **l.33's reading marked as this RFC's own** (comment 7914475689, point 3): done, in the words this list had.
- **This RFC accepted no later than RFC-0001 to RFC-0003** (the same comment, point 5): kept. They are Proposed here, and the shared table says that RFC-0004's acceptance binds nothing on their side.
- **The sentences on numbers:** done. RFC-0003 l.94 and RFC-0004 l.150, the same way; RFC-0004 l.177; RFC-0001 l.7, RFC-0002 l.7 and RFC-0003 l.6.
- **ADR-0001, accepted by #126:** done, RFC l.185 and l.195.
- **The moved citations** (C92-1, R92-M1, R92-M2): done, and every other citation checked.
- **What ADR-0014, ADR-0016 and ADR-0017 changed:** done, S1, S2, S15, C4, K2, K10, H1, H3, l.199 and the count.
- **The report to the owner:** the coordinator's, below.

The report to the owner names three clauses that the words shown on 2026-12-17 left out and that were not asked again. The coordinator reads each as adding no commitment:
- 5: "and nothing else now", which restricts spending;
- 6: "distribution", among the terms decided only when a target needs them;
- 7(b): "by the first row, with the first target on another OS", which says how and when ADR-0005 l.35 is amended.

It also names l.33's reading, by the coordinator's disposition under comment 7914475689.

The coordinator put in the pull request's number, #128 (`249afc6`), and the board's entry (`3c66ae3`). The entry names a revision, so it is the coordinator's to move when a later one is put forward.

Owed, each by a reviewed change of its own:
- `PROJECT.md` l.8 (7(a));
- `ROADMAP.md` (3, 4);
- ADR-0005 l.35, amended (7(b)), later: with the first target on another OS, a time that rests on the coordinator's reading;
- ADR-0005 l.34, later, in three parts: for a capability, with the first target that lacks one; for memory and the stack, with v0.2's step 4, as RFC-0002 l.183 lists it; for the C layout, with the FFI task's RFC;
- spec §6.3's status for a missing signing tool, with the first target whose platform requires a signature.

ADR-0001's acceptance (9) was owed too, and pull request #126 made it. Decision 5's figure comes back to the owner before anything is bought.

After acceptance, checked against the board at `50e46b9`:
- ADR-0001's status line, by the small pull request that records VTX-031 as done. It says "Its direction for targets after v0.1 is RFC-0004's to carry, which is Proposed." It should say: "Its direction for targets after v0.1 is carried by RFC-0004, accepted in pull request #128." Done by that pull request ("Closing");
- R0, which waits for VTX-011, still in the backlog; then R1;
- then R2 and R3, which wait for R1 alone. VTX-028, which edited the trap routine that R2 moves, is done (`fad7ad5`, #115);
- then R4. R2, R3 and R4 come before v0.2's step 4.

For whoever writes a release's text: the release gate of Owner decision 1 (RFC l.187) reaches v0.1. A release that calls a target supported needs a Tier-1 record, and RFC l.58 calls Linux x86-64 "Tier 1 (provisional)" until a second build host and the harness work's records exist. VTX-036's text, the release artifact's, must follow RFC l.187 and l.58: "Tier 1 (provisional)", with the record of VTX-011's conformance run that l.58 names as the first. VTX-036's acceptance says so since the change that closes this task.

R1 needs `compiler/codegen/mod.rs`, which `compiler/lib.rs` l.30–32 reserves to the coordinator, and R1 and R4 edit `docs/architecture/compiler.md`. Also the coordinator's: tasks for R0 to R4 on the board; the FFI task, from the shared table's row; and VTX-013's entry amended as that table says. VTX-013 and VTX-032 depend on VTX-031; VTX-013 waits for VTX-011, VTX-012 and VTX-027 too, and VTX-032 for VTX-013 and VTX-016. RFC-0001 to RFC-0003 (VTX-012) can be put forward once this has merged.

## Owner approval if applicable
Thirteen questions under the RFC's "Owner decision", all answered, as the coordinator reports the sessions:
- 1 to 12 on 2026-12-17, each as recommended;
- on 2026-12-18, three clauses of 2 and 4 and four of 7, 8 and 11, which the questions of 2026-12-17 had left out;
- three more clauses, of 5, 6 and 7(b), not asked again: the coordinator reads them as adding no commitment, 5's as restricting spending, and the report to the owner at acceptance names them, as listed above;
- 13 by the owner's choice of "Rule on main at acceptance", which reached the coordinator on 2026-12-21.

The answers accept no text.

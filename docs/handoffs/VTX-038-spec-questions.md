# Engineering handoff

Task ID: VTX-038
Primary: Claude (Claude Code; session vertex-architecture)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent, same-vendor agent reviews, and ChatGPT. Which reports and approvals the final head has is on the pull request, not here.
Branch: `docs/VTX-038-spec-questions`
Base SHA: `5ad30dd441ea48c29c5a6ba00df998f90cb80065`, `main` with pull requests #125 and #132, merged the ordinary way as `184bd5d8a478d6e5aa222385ccfa2b222a79c0a3`. The branch began on `3c9bfb551c9315496ed695a21a1d7cfe205704cc`.
Head SHA: the coordinator is told it; a file cannot name the commit that holds it.
Commits: `86db9b7bf1bbc4ec7d232a0ce5e8238915f102be`, a draft of the record; `184bd5d`, the merge of `main`; `55b56ae497324ae80785f92eef425341b888edef`, the record as Proposed, the board entry and this handoff, which the coordinator read whole; `f16974c317cc4ab232242764deda34b115aca08d`, the acceptance, still as ADR-0018; then the move to RFC-0005, and the board's `head_sha`, which names that commit. Any later commit is in the pull request.
Status: RFC-0005, first written as ADR-0018, is accepted in pull request #134, which adds it: in force when that pull request merges, and not before. That needs, at the exact final head, a specification guardian's report, both vendors' approval and the report to the owner (`GOVERNANCE.md`, "Delegated engineering authority").

## Scope and acceptance criteria
One record for two open cases of the specification, issues #123 and #127. The acceptance text is VTX-038's in `orchestration/tasks/board.json`. Issues #120 and #122 are not in it, nor is anything in `tests/conformance/`.

## Specification and ADR references
- Specification, introduction (l.4, l.5, l.8, l.9): who decided, which records, what a rule names.
- Q1: specification section 3.2 (l.131), section 3.1; ADR-0008 N1, N3, N4, N5 and "Reading of N4, recorded at acceptance".
- Q2: specification sections 4.5 (S6) and 6.2 (l.362); ADR-0010 C5 and "Follow-up".
- VTX-011's handoff, "Known limitations", 1, and decision 11.

## Implementation and files changed
- `docs/rfcs/0005-empty-argument-list-and-silence-on-success.md`, new. 0005 is the next number after 0004; no branch here uses it. The content is that of ADR-0018 at `f16974c`, in the order of `docs/rfcs/TEMPLATE.md`, with the sections that were missing.
- `orchestration/tasks/board.json` and `orchestration/tasks/README.md`: VTX-038's own entry and row. VTX-037 is on a branch of its own, so the two entries meet at the same place in both files.
- This handoff.
- `docs/specification/language-v0.1.md`, six lines, none moved: four of the introduction (l.4, l.5, l.8, l.9), section 3.2 (l.131) and section 6.2 (l.362). l.5, l.8 and l.9 spoke of ADRs only, which RFC-0005 makes untrue or incomplete. The new clauses name their decision, (Q1) and (Q2), as l.8 asks.
- `docs/decisions/0008-nesting-limit.md`: a note at the end of N4 (l.46) points to Q1.
- `docs/decisions/0010-command-behaviour.md`: a note at the end of C5's status line (l.389) points to Q2. Both notes are at the end of a line that was there, because other files cite later lines of these records by number (ADR-0016 l.554 and VTX-011's handoff l.215 for ADR-0010; VTX-012's handoff on pull request #130 for ADR-0008).

The record was first written as Proposed. The coordinator chose to accept it in the same pull request, with its texts, so that both vendors approve once. No code follows from it.

## Decisions (accepted vs proposed)
Both answers are accepted once the pull request merges, and neither depends on the other:
- **Q1:** the `(` of an argument list opens a level unless the next token is `)`. This is not issue #123's wording, which differs from the compiler for `f(;` and `f(,)` at depth 128.
- **Q2:** `check` and `build` write nothing to standard error with status 0. `--help` and `-h` stay free, as ADR-0010 has it.

## Exact test commands and observed results
`E` is `vertex-evidence/VTX-038`, `Q` is `vertex-evidence/spec-questions`, both outside the repository; `V` is `target/debug/vertex`, built with `orchestration/capped cargo build --locked --offline -p vertex-cli`; `W` is a scratch directory.

| Command | Result |
| --- | --- |
| `python3 -I Q/check_texts.py .`, before the texts were applied, on `55b56ae` | exit 0: each text to be replaced occurs once in its file. It covers the drafts for #120 and #122 as well |
| `python3 -I E/check_applied.py .` | exit 0, "0 failed". It reads the six pairs of texts from the record: each old text occurred once on `main` and is gone, each new one occurs once, and the specification is `main`'s with those replacements and nothing else. It also checks the notes in ADR-0008 and ADR-0010, the sections of the RFC template, and that nothing else names ADR-0018; and it lists every line in which the RFC differs from ADR-0018 at `f16974c`. Its first form failed 11 checks on `55b56ae`, this one 10 on `f16974c` |
| `orchestration/capped cargo test --locked --offline --workspace kinds_match_the_table_in_the_specification_file` | passes. It compares section 6.2's table of kinds with the compiler's list; the table is not changed |
| `orchestration/capped cargo test --locked --offline -p vertex-compiler --lib diagnostics` | 24 passed; among them the test above |
| `orchestration/capped python3 -I tests/conformance/test_runner.py` | 181 of 181. It loads `test_parts.py`, which reads the specification's file as well |
| `orchestration/capped python3 -I E/model_argument_list.py V W 5 5` | exit 0. 199,287 sources: Q1's wording differs from the compiler on none, issue #123's on 534, "always opens a level" on 124 |
| `orchestration/capped python3 -I Q/probes/probe.py V W` | exit 0, "0 not as expected" |
| `orchestration/capped python3 -I Q/probes/probe-123-next-token.py V W` | exit 0, "0 not as expected" |
| `orchestration/capped python3 -I E/probe_status_0.py V W COPY` | exit 0, "0 not as expected". `COPY` holds `tests/conformance/fixtures` as on `main` at `5ad30dd`, compared with `diff -r` |
| `sh E/other_tools.sh` | `gcc`, `rustc` and `python3` write nothing for a correct program. `clang`, `go` and `tcc` are not installed |
| `python3 -I orchestration/check_board.py`, `python3 -I orchestration/check_harness.py` | exit 0 |

The compiler does what both texts say, so there was nothing to stop for.

## Skipped tests and why
- `orchestration/checks.sh`: not run by the author. No code changes; the coordinator runs it on the final head.
- The probes ran on an ordinary debug build, not on the official executable.
- Status 3 was read in the source and not run: no source makes the compiler fail.

## Correctness/security review notes
- The model for Q1 was written by someone who had read the parser. It checks the wording and is no second opinion on the parser.
- Q2's strength is a promise for later versions, which the record names as its cost.

## Known limitations and outstanding questions
1. **The form of the record: settled.** It was written as an ADR, by the third row of the skill's table. The specification guardian's report on pull request #134 confirms both answers and their texts and asks for an RFC: `GOVERNANCE.md` l.11 decides over that row. The coordinator chose the move. It reached this file through the coordinator; its author has not read the report itself. The branch keeps its name.

**What the acceptance changes in `tests/conformance/`**, words only and no expected result, for a change of its own after the merge, which the coordinator hands to that directory's writer:

For Q1:
- `fixtures/3.2-nesting/call-without-arguments-at-the-limit.expect` and `call-statement-without-arguments-at-the-limit.expect`: the `open:` line of each goes.
- `FIXTURES.md` l.169, "What is not here": the entry on the position of that error goes.
- New negative fixtures become possible, at depth 128: `f(); if true { }`, `x = f() + 1` and `f(;`. They would change `counts.txt`.

For Q2:
- `FIXTURES.md` l.88: "The runner lets them write no other line either, by a rule of its own." becomes section 6.2's rule.
- `FIXTURES.md` l.100: the first entry of "Rules of the runner's own" goes. What it says of `--help` and `-h` should be kept, for instance at l.88.
- `runner/check.py` l.21–22, `NOTHING_THERE`: the message cites section 6.2 in place of the runner's reason and issue #127.
- `runner/check.py` l.156–158: the comment "The runner's own rule".
- `test_wrong_passes.py` l.203 and l.218–219, two docstrings, and l.209 and l.223–225, the message as they quote it. The numbers are those of `main` at `5ad30dd`; VTX-037's branch moves them.

VTX-011's handoff names both cases as open (l.158, l.307, l.384 to l.388, l.396). It is the record of that task and can stay.

## Review findings and resolution
The coordinator read `55b56ae` whole and agreed with both answers. That is not a review of the final head. No finding is open.

## Next ready tasks and blockers
After the merge: the change to `tests/conformance/` above. Issues #123 and #127 are the coordinator's to close. Nothing here blocks v0.1.

## Owner approval if applicable
Not asked. The owner is told of an acceptance and may overrule it.

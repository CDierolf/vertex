# Engineering handoff — VTX-020, source size limit: decision and specification text

Task ID: VTX-020
Primary: Claude (coordinator session)
Reviewer: Claude specification guardian agent and Claude reviewer agent (same-vendor agent reviews, not independent ones)
Branch: `docs/adr-0009-source-size-limit`
Base SHA: `e683f82` (`origin/main`)
Head SHA: see `orchestration/tasks/board.json`, field `head_sha` of VTX-020
Status: `done`. Merged as `1252f9f` (pull request #37).

## Scope and acceptance criteria
Board: ADR-0009 answers what `check` and `build` do with a program too large for code generation, and is accepted the way GOVERNANCE.md requires of a foundational change. The specification gains its text and the compiler's list of diagnostic kinds gains `source-too-large` in the same change. No behaviour is implemented.

The task was added to the board by this change. The specification guardian asked for it: the text and the kind have to land with the record that decides them, and VTX-010's paths do not include the specification.

## Specification and ADR references
- `docs/decisions/0009-source-size-limit.md`: the record, with the question, the evidence, the alternatives and the decision Z1 to Z5.
- ADR-0006 O5, O7, O8; ADR-0008, whose form this follows; the handoff of VTX-009, limitation 1, where the gap was found.

## Implementation and files changed
- `docs/decisions/0009-source-size-limit.md`: new.
- `docs/specification/language-v0.1.md`: the header (decision authority, list of records), section 2.1 (the limit), section 6.2 (a first row in the table of kinds; the first phase; that such a file has one error and what its length is), section 6.3 (code generation's limits are no limit of the language).
- `compiler/diagnostics/mod.rs`: `Kind::SourceTooLarge`, first in `Kind::ALL`, written `source-too-large`. Nothing produces it yet.
- `compiler/diagnostics/tests.rs`: the list of specified identifiers has fourteen.
- `orchestration/tasks/board.json` and its reading copy: this task; VTX-010 now depends on it.

## Decisions (accepted vs proposed)
ADR-0009 was `Proposed` up to `ec4331b`, the revision the guardian and the reviewer confirmed. The commit after it sets it to `Accepted`, by the coordinator, with the last corrections of both; the branch merges only when both have confirmed that commit.

## Exact test commands and observed results
- The test that failed first: the first commit of the branch, `d87f590`, added the row `source-too-large` to the specification's table and nothing to the compiler. `orchestration/checks.sh` there: `FAIL  test`, from `diagnostics::tests::kinds_match_the_table_in_the_specification_file`. The reviewer saw the same failure when it applied the row in its own copy.
- With the kind in the compiler: `orchestration/capped cargo test -p vertex-compiler --lib --locked diagnostics`: 24 passed.
- `orchestration/checks.sh` at the head: see the pull request; all six pass.
- Changes made on purpose to see a test fail, each in turn and then undone: the identifier written `source-too-big`; the new kind moved to the end of `Kind::ALL`; the new row taken out of the specification's table. Results are in the pull request's description.
- A second computation: none. The identifier of a kind has no meaning that can be computed another way; the test against the specification's table is the check that two places agree.
- The measurements behind the record are in the record, with who made each. They come from scratch tests that are not in the repository.

## Skipped tests and why
None of the behaviour of Z2 to Z4 is tested, because none is implemented: there is no command yet that reads a source file.

## Correctness/security review notes
The limit bounds the size of the compiler's input before any stage runs. It does not bound memory to a small number: 6 to 9 GiB at the limit, by measurement and estimate.

## Known limitations and outstanding questions
- Until VTX-010 merges, the specification describes a rejection that no command performs. The command-line tool does not exist yet, so no command contradicts it either.
- `compiler/lexer/mod.rs` describes the decoding phase as reporting invalid UTF-8; that is still what the lexer does. Where the size check lives is VTX-010's choice.

## Review findings and resolution
In the record, under "Review", and on pull request #37 in full: two passes by each agent, at `29f2ead` and at `ec4331b`. Both then confirmed the acceptance commit, `abe204f`: the guardian with no objection, the reviewer with an approval. CI passed both jobs on it (run 48365125529), and the coordinator session merged it, squashed, as `1252f9f`.

## Next ready tasks and blockers
VTX-010 is ready. Its validation list is in the record.

## Owner approval if applicable
None is required before acceptance: GOVERNANCE.md asks for a report to the owner, who may overrule the decision. The coordinator told the owner in its session on 2026-12-09, after the merge.

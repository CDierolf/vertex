# Engineering handoff

Task ID: VTX-038
Primary: Claude (Claude Code; session vertex-architecture)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent, same-vendor agent reviews, and ChatGPT. None has reviewed it yet.
Branch: `docs/VTX-038-spec-questions`
Base SHA: `5ad30dd441ea48c29c5a6ba00df998f90cb80065`, `main` with pull requests #125 and #132, merged the ordinary way as `184bd5d8a478d6e5aa222385ccfa2b222a79c0a3`. The branch began on `3c9bfb551c9315496ed695a21a1d7cfe205704cc`.
Head SHA: the coordinator is told it; a file cannot name the commit that holds it.
Status: in progress. ADR-0018 is Proposed.

## Scope and acceptance criteria
One record for two open cases of the specification, issues #123 and #127. The acceptance text is VTX-038's in `orchestration/tasks/board.json`. Issues #120 and #122 are not in it, nor is anything in `tests/conformance/`.

## Specification and ADR references
- Q1: specification section 3.2 (l.131), section 3.1; ADR-0008 N1, N3, N4, N5 and "Reading of N4, recorded at acceptance".
- Q2: specification sections 4.5 (S6) and 6.2 (l.362); ADR-0010 C5 and "Follow-up".
- VTX-011's handoff, "Known limitations", 1, and decision 11.

## Implementation and files changed
- `docs/decisions/0018-empty-argument-list-and-silence-on-success.md`, new. 0018 is the next number after 0017; no branch uses it.
- `orchestration/tasks/board.json` and `orchestration/tasks/README.md`: VTX-038's own entry and row. VTX-037 is on a branch of its own, so the two entries meet at the same place in both files.
- This handoff.

The specification, ADR-0008 and ADR-0010 are not changed. The record's "The texts" says what an acceptance puts into them, as ADR-0016 did it: Proposed first, then the texts with the acceptance.

## Decisions (accepted vs proposed)
Both answers are proposed, and neither depends on the other:
- **Q1:** the `(` of an argument list opens a level unless the next token is `)`. This is not issue #123's wording, which differs from the compiler for `f(;` and `f(,)` at depth 128.
- **Q2:** `check` and `build` write nothing to standard error with status 0. `--help` and `-h` stay free, as ADR-0010 has it.

## Exact test commands and observed results
`E` is `vertex-evidence/VTX-038`, `Q` is `vertex-evidence/spec-questions`, both outside the repository; `V` is `target/debug/vertex`, built with `orchestration/capped cargo build --locked --offline -p vertex-cli`; `W` is a scratch directory.

| Command | Result |
| --- | --- |
| `python3 -I Q/check_texts.py .` | exit 0: each text to be replaced occurs once in its file. It covers the drafts for #120 and #122 as well |
| `orchestration/capped python3 -I E/model_argument_list.py V W 5 5` | exit 0. 199,287 sources: the proposed wording differs from the compiler on none, issue #123's on 534, "always opens a level" on 124 |
| `orchestration/capped python3 -I Q/probes/probe.py V W` | exit 0, "0 not as expected" |
| `orchestration/capped python3 -I Q/probes/probe-123-next-token.py V W` | exit 0, "0 not as expected" |
| `orchestration/capped python3 -I E/probe_status_0.py V W COPY` | exit 0, "0 not as expected". `COPY` holds `tests/conformance/fixtures` as on `main` at `5ad30dd`, compared with `diff -r` |
| `sh E/other_tools.sh` | `gcc`, `rustc` and `python3` write nothing for a correct program. `clang`, `go` and `tcc` are not installed |
| `python3 -I orchestration/check_board.py`, `python3 -I orchestration/check_harness.py` | exit 0 |

The compiler does what both proposed texts say, so there was nothing to stop for.

## Skipped tests and why
- `orchestration/checks.sh`: not run by the author. No code changes; the coordinator runs it on the final head.
- The probes ran on an ordinary debug build, not on the official executable.
- Status 3 was read in the source and not run: no source makes the compiler fail.

## Correctness/security review notes
- The model for Q1 was written by someone who had read the parser. It checks the wording and is no second opinion on the parser.
- Q2's strength is a promise for later versions, which the record names as its cost.

## Known limitations and outstanding questions
1. **The form of the record.** It is an ADR by the third row of the skill's table, a case the specification does not decide, met while implementing. `GOVERNANCE.md` asks for an RFC for a change of the language's meaning. The owner's answer that an ADR is enough covered ADR-0014 and ADR-0016 only. The guardian should say whether the third row is enough here.
2. **When the texts go in.** The record can merge as Proposed and be accepted in a second pull request, or be marked accepted in this one, with the texts, before the two vendors approve. That is the coordinator's to choose.

**What an acceptance changes in `tests/conformance/`**, words only and no expected result, for a change of its own:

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
None yet.

## Next ready tasks and blockers
After the acceptance: the change to `tests/conformance/` above, and the coordinator closes issues #123 and #127. Nothing here blocks v0.1.

## Owner approval if applicable
Not asked. The owner is told of an acceptance and may overrule it.

# Engineering handoff

Task ID: VTX-036, the release gate only (`gate.py`). The release package and the release workflow have handoffs of their own.
Primary: Claude (vertex-architecture)
Reviewer: vertex-review (a Claude session that wrote none of this), then ChatGPT
Branch: feat/VTX-036-release-gate
Base SHA: e9b0691d087a6ea2b32103002b7c9275beb6159f (`main` with the release package, merged in as 2e1faf3; the branch began at 6e41ce0758bf1cd7e9086f4485709e596637ecc3)
Head SHA: 891311f1ee0b0657fa7e50c3a15f97fced204cad (the code; this handoff is the commit after it)
Status: vertex-review approved 81b92b0 and 6b536ca. The merge of `main` and the tests for R036-6 wait for its confirmation, then ChatGPT's review. `gate.py` is the file of 6b536ca

## Scope and acceptance criteria

`orchestration/release/gate.py` answers one question for the first job of the release workflow: may this commit be released? It serves the part of VTX-036's acceptance that says the executable is built "from reviewed, tagged source". Nothing calls it yet: `.github/workflows/release.yml` comes in a pull request of its own.

It passes when all of this holds:

| | Check |
| --- | --- |
| 1 | The tag is `v` and the version in the commit's `Cargo.toml` |
| 2 | The commit is on `main` |
| 3 | One pull request was merged into `main` as that commit, and its last head is approved by the owner, or by a vendor's bot whose review names that head in its text. Whoever opened the pull request does not count. If neither the owner nor a bot opened it, only the owner counts. None of the three asks for changes |
| 4 | Every run of CI for the push of that commit to `main` passed |
| 5 | The environment `release` waits for the owner and for nobody else, and does not stop the owner from approving a run that the owner's own tag started |

Exit status 0 is a pass, 1 a refusal with every reason, 2 "nothing can be said". Only 0 is a pass. Exactly one of `--tag TAG` and `--rehearsal` has to be given; a rehearsal leaves out check 1 and nothing else.

## Specification and ADR references

- VTX-036's acceptance in `orchestration/tasks/board.json`.
- `GOVERNANCE.md`: who reviews, and that a release is the owner's decision.
- `.claude/skills/vertex-merge/SKILL.md`, step 9: what `commit_id` does not show.

It changes nothing about the language, the ABI or the IR.

## Implementation and files changed

- `orchestration/release/gate.py`: Python's standard library and `git show`. It sends GET requests only, follows no redirect and no next page to another server, and never prints the token.
- `orchestration/release/test_gate.py`: 41 tests against a server on this machine that stands in for GitHub.
- This handoff.

## Decisions (accepted vs proposed)

No accepted decision changes. Choices made here, for the reviewer:

- **Only the owner and the two bots count as reviewers.** In a public repository anybody can approve.
- **The environment waits for the owner alone.** Any one of the listed reviewers can approve, so a second one could release without the owner. The coordinator confirmed this.
- **API version 2022-11-28.** The next one, 2026-03-10, has no `merge_commit_sha`, which check 3 needs.

## Exact test commands and observed results

At 891311f1ee0b0657fa7e50c3a15f97fced204cad, on Linux x86-64 with Python 3.13.7:

- `orchestration/capped python3 -I orchestration/release/test_gate.py`: 41 tests, OK.
- `orchestration/checks.sh`: exit 0 on a clean tree. Its last check, "test of the release package", which came with `main`, runs `python3 -I -B -m unittest discover -s orchestration/release`: 107 tests, of which 41 are the gate's. The author runs it again on the commit with this handoff, which changes nothing else; the pull request says what came of it.
- `python3 -I orchestration/check_board.py` and `python3 -I orchestration/check_harness.py`: pass.

**Expected results first.**
- *First version.* The tests were written, and run, before `gate.py` existed; they failed because there was no module to import. Tests and gate are in one commit, so Git does not show that order. Afterwards one test was corrected, because its stand-in answered with another commit's run of CI, and several were added.
- *After the review.* The tests for its five findings are a commit of their own, 772bd39, and fail there: 56 failures and errors, in the places the findings name. The gate follows in f009f89.

**Mutation check.** Single defects, each in a copy of the file outside the repository:

| Round | Defects | Result |
| --- | --- | --- |
| 1, at 50356b5 | 78 of the author's | 5 survived; tests added |
| 2 | the same | **Invalid.** The tests failed without a defect too, so it measured nothing. The driver now refuses to start then |
| 3 and 4, at fc01af0 and 81b92b0 | the same | all caught |
| the reviewer's, at 81b92b0 | 26 others | 19 survived, 4 of which would pass a wrong release (R036-3) |
| 5, at f009f89 | 126: the 78, the 26 and 22 for the new code | 7 survived; tests made sharper |
| 6, at 12e6e4b | 125 | 124 caught, 1 survived |
| the reviewer's, at 6b536ca | 62, of them 37 new | 7 survived, 3 of which would pass a wrong release (R036-6) |
| 7, at 891311f | 130: the 125, the reviewer's three of R036-6 and two more on the pages | 128 caught, 2 survived |

- *The other survivor of round 7* asks for more than 100 reviews on a page. It makes no difference: GitHub gives 100 at most, and so does the stand-in.
- *The survivor of rounds 6 and 7* compares the author's login without regard to case. It makes no difference: GitHub has no two logins that differ only in case, and both names come from GitHub.
- *One of the reviewer's 26 is no longer planted.* It printed a value of an answer without quotes. The code now does that, because one function escapes every line, and a defect that takes this away is caught.

**On GitHub's real answers.** The gate's functions ran without a login on `vitejs/vite`, which has nothing to do with this project, again at 12e6e4b. Checks 2 and 4 passed; checks 3 and 5 refused, rightly, since that project has other reviewers. On the list of pull requests the gate followed GitHub's link to the second page and stopped at a limit of two, set for that run; no list of several pages was read to its end. The first such run found that API version 2026-03-10 lacks a field; with it, every release would have ended in "nothing can be said".

## Skipped tests and why

- **No second computation.** The gate compares fields of GitHub's answers with fixed values and works nothing out that could be computed another way. The run on real answers is what checks the reading of those fields.
- `orchestration/checks.sh` on the first two heads was run by vertex-review, at 81b92b0 and at 6b536ca: exit 0 both times. It did not run the gate's tests then. The coordinator did not run it on either. On this head the author ran it (above).
- **Never tried: the gate with a token, and on this repository.** The first time will be the rehearsal of the release workflow. A permission that the workflow's token lacks would give status 2.
- CI has not run on this branch yet, since it was not pushed when this was written. Its step "Test of the release package", which came with `main`, runs these tests too.

## Correctness/security review notes

- An answer that is missing, cut short, malformed, an error, a redirect or on another server is never a pass. One test takes away or replaces each field of the good answers in turn.
- The token goes only to the address in `GITHUB_API_URL`, which the runner sets.
- What it prints of others' text is logins, the tag, the version and fields of CI's runs. Every line is escaped, so that nobody's text can look like a line of the gate.
- Whatever goes wrong inside a check gives status 2, and not Python's own 1.

## Known limitations and outstanding questions

- **Somebody must act before March 2028.** GitHub supports an API version for 24 months after the next one; 2026-03-10 followed this one. After that GitHub answers 410, and the gate stops every release until check 3 finds the merge commit in another way.
- A bot's review has to hold the full SHA of the last head in its text, as the merge gate asks. That the text covers the whole change, the gate cannot see.
- **An approval that names only the short SHA is refused.** By the coordinator's reading of GitHub, ChatGPT's approvals have the full 40 characters from #117 on, and those of #114 to #116 have the 7-character form. So a commit that one of those three merged could not be released on ChatGPT's approval. The gate stays strict. The way out is a review that names the head in full.
- It knows who opened a pull request, not who wrote it, and it does not look at what was merged before this commit.
- An approval by a reviewer whom the owner brought in is not counted. The owner's own approval is the way out.
- A run of CI that a later push cancelled is refused until it is run again.
- The workflow that runs, and this file with it, are the tagged commit's own. Only a rule on who may push a `v*` tag protects against a tag on a commit with a changed gate.
- **Two settings of the environment are not checked, and are on the owner's list:**
  - Whether administrators may bypass the rules. GitHub's answer has a field for it, `can_admins_bypass`, that its documentation does not name (read 2026-12-31). A gate that needs it would stop every release if it went away. It was `true` in the four environments of `vitejs/vite`.
  - Which tags may use the environment. The answer says only that a rule exists; the patterns take another request.
- A pre-release such as `v0.1.0-rc.1` needs a commit whose `Cargo.toml` has that version, and `v0.1.0` then needs another commit.

## Review findings and resolution

vertex-review approved 81b92b0 with nonblocking suggestions. It is a same-vendor review.

| Finding | Resolution |
| --- | --- |
| R036-1 (P3): an answer cut short on the wire ends with status 1 | Fixed: status 2, for whatever `http.client` raises and for anything unexpected |
| R036-2 (P3): `commit_id` alone ties an approval to the head | Fixed: a bot's review must name the full head. The owner's need not, since the owner confirms the head outside GitHub |
| R036-3 (P3): 19 of 26 planted defects survive | Tests added. The exact queries are held, and one stand-in filters CI's runs by the query as GitHub does |
| R036-4 (P4): cases that pass and are not named | A full page of reviews without a next link: the gate asks for the next page. An outsider's pull request needs the owner. `prevent_self_review` is refused. The rest is in the file's "What it cannot see" |
| R036-5 (P4): a lost `--tag` gives a rehearsal's pass | Fixed: one of `--tag` and `--rehearsal` has to be given |
| R036-6 (P4, at 6b536ca): three defects in the code for R036-4 would pass a wrong release, and no test notices | Tests added; the code was right and is unchanged. An outsider's pull request with the owner's approval of an earlier head, or a dismissed one. Up to 350 reviews that the stand-in cuts into pages by the query, as GitHub does, without naming a next page |

Before that the coordinator read the file and asked for this handoff; that was not a review.

## Next ready tasks and blockers

- vertex-review confirms the difference from 6b536ca, then the coordinator opens the pull request.
- `release.yml` calls this file in its first job. Its branch takes `main` when this is there.

## Owner approval if applicable

Not needed for this file. The release workflow that calls it, the environment, the tag rule and every release are the owner's.

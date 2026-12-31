# Engineering handoff

Task ID: VTX-036, the release gate only (`gate.py`). The release package and the release workflow have handoffs of their own.
Primary: Claude (vertex-architecture)
Reviewer: to be named: a Claude reviewer that wrote none of this, then ChatGPT
Branch: feat/VTX-036-release-gate
Base SHA: 6e41ce0758bf1cd7e9086f4485709e596637ecc3
Head SHA: eb586c72bcd362cbc8569fcf2eebf743613a7adb (the code; this handoff is the commit after it)
Status: ready for review; local, not pushed

## Scope and acceptance criteria

`orchestration/release/gate.py` answers one question for the first job of the release workflow: may this commit be released? It serves the part of VTX-036's acceptance that says the executable is built "from reviewed, tagged source". Nothing calls it yet: `.github/workflows/release.yml` comes in a pull request of its own.

It passes when all of this holds:

| | Check |
| --- | --- |
| 1 | The tag is `v` and the version in the commit's `Cargo.toml` |
| 2 | The commit is on `main` |
| 3 | One pull request was merged into `main` as that commit; its last head is approved by the owner or by a vendor's bot that did not open it; none of these asks for changes |
| 4 | Every run of CI for the push of that commit to `main` passed |
| 5 | The environment `release` waits for the owner, and for nobody else |

Exit status 0 is a pass, 1 a refusal with every reason, 2 "nothing can be said". Only 0 is a pass. Without `--tag` it is a rehearsal, which leaves out check 1.

## Specification and ADR references

- VTX-036's acceptance in `orchestration/tasks/board.json`.
- `GOVERNANCE.md`: who reviews, and that a release is the owner's decision.
- `.claude/skills/vertex-merge/SKILL.md`, step 9: what `commit_id` does not show.

It changes nothing about the language, the ABI or the IR.

## Implementation and files changed

- `orchestration/release/gate.py`: Python's standard library and `git show`. It sends GET requests only, follows no redirect and no next page to another server, and never prints the token.
- `orchestration/release/test_gate.py`: 28 tests against a server on this machine that stands in for GitHub.
- This handoff.

## Decisions (accepted vs proposed)

No accepted decision changes. Choices made here, for the reviewer:

- **Only the owner and the two bots count as reviewers.** In a public repository anybody can approve.
- **The environment waits for the owner alone.** Any one of the listed reviewers can approve, so a second one could release without the owner. The coordinator confirmed this.
- **API version 2022-11-28.** The next one, 2026-03-10, has no `merge_commit_sha`, which check 3 needs.

## Exact test commands and observed results

At eb586c72bcd362cbc8569fcf2eebf743613a7adb, on Linux x86-64 with Python 3.13.7:

- `orchestration/capped python3 -I orchestration/release/test_gate.py`: 28 tests, OK.
- `orchestration/capped python3 -I -B -m unittest discover -s orchestration/release`: 28 tests, OK. This is the command that the release package's pull request adds to `orchestration/checks.sh` and CI.
- Started as a program without a token, and without `--commit`: status 2 both times.
- `python3 -I orchestration/check_board.py` and `python3 -I orchestration/check_harness.py`: pass.

**Expected results first.** The tests were written, and run, before `gate.py` existed; they failed because there was no module to import. Tests and gate are in one commit, so Git does not show that order. Changed in the tests after the gate was written:

- One test was wrong: its stand-in answered with another commit's run of CI.
- One case was too strict: any account may have opened the pull request.
- Added: an outsider's pull request, changes that the owner asks for, a token with a line break, and what the mutation check asked for.

**Mutation check.** 78 single defects, each in a copy of the file outside the repository:

| Round | Result |
| --- | --- |
| 1, at 50356b5 | 73 caught, 5 survived: a missing field taken as empty; a failure of `git` not looked at; two environments of the same name; no message of its own for a missing reviewer; an empty tag taken as a rehearsal. Tests added for all five |
| 2 | **Invalid.** The tests failed without a defect too, so it measured nothing. The driver now refuses to start then |
| 3, at fc01af0 | 78 caught |
| 4, at 81b92b0 | 78 caught. After it only comments in `gate.py` changed |

**On GitHub's real answers.** The gate's functions ran without a login on `vitejs/vite`, which has nothing to do with this project. Checks 2 and 4 passed; checks 3 and 5 refused, rightly, since that project has other reviewers. On the list of pull requests it followed GitHub's link to the second page and stopped at a limit of two, set for that run; no list of several pages was read to its end. An earlier run of this found the API version's missing field; with it, every release would have ended in "nothing can be said".

## Skipped tests and why

- **No second computation.** The gate compares fields of GitHub's answers with fixed values and works nothing out that could be computed another way. The run on real answers is what checks the reading of those fields.
- `orchestration/checks.sh` was not run by the author; the coordinator runs it.
- **Never tried: the gate with a token, and on this repository.** The first time will be the rehearsal of the release workflow. A permission that the workflow's token lacks would give status 2.
- No step of CI runs these tests until the release package's pull request is on `main`. After that, `main` is merged into this branch, so that CI runs them on the head that is reviewed last.

## Correctness/security review notes

- An answer that is missing, cut short, malformed, an error, a redirect or on another server is never a pass. One test takes away or replaces each field of the good answers in turn.
- The token goes only to the address in `GITHUB_API_URL`, which the runner sets.
- What it prints of others' text is the reviewers' logins, the tag, the version and fields of CI's runs.

## Known limitations and outstanding questions

- **Somebody must act before March 2028.** GitHub supports an API version for 24 months after the next one; 2026-03-10 followed this one. After that GitHub answers 410, and the gate stops every release until check 3 finds the merge commit in another way.
- `commit_id` shows that GitHub counts an approval for the last head, and not that the reviewer read that head: GitHub moves it when only `main` was merged in. The merge gate reads the review itself; this gate relies on that.
- The workflow that runs, and this file with it, are the tagged commit's own. Only a rule on who may push a `v*` tag protects against a tag on a commit with a changed gate.
- **Two settings of the environment are not checked, and are on the owner's list:**
  - Whether administrators may bypass the rules. GitHub's answer has a field for it, `can_admins_bypass`, that its documentation does not name (read 2026-12-31). A gate that needs it would stop every release if it went away. It was `true` in the four environments of `vitejs/vite`.
  - Which tags may use the environment. The answer says only that a rule exists; the patterns take another request.
- A pre-release such as `v0.1.0-rc.1` needs a commit whose `Cargo.toml` has that version, and `v0.1.0` then needs another commit.

## Review findings and resolution

The coordinator read `gate.py` whole at 81b92b0 and asked for the limit about `commit_id`, now in the file, and for this handoff. That was a coordinator's reading and not the review.

## Next ready tasks and blockers

- The release package's pull request merges first.
- Then `main` is merged in here, and the review is made on that head.
- `release.yml` calls this file in its first job.

## Owner approval if applicable

Not needed for this file. The release workflow that calls it, the environment, the tag rule and every release are the owner's.

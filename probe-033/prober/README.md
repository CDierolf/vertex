# VTX-033, second computation (probe2)

A reference for `orchestration/fastpath.py`, written from `orchestration/FASTPATH.md`, and a
seeded comparison through the command line. Nothing of the branch was run, imported or compiled
here, and nothing of it was read except the manual.

## What was read, and when
1. Before the first reference: the manual at `08d84e3`, VTX-033's board entry, `check_board.py`
   and the playbook on main, the vertex-merge skill, passages of `GOVERNANCE.md`, the `fastpath`
   job of `8a63ff7:.github/workflows/ci.yml`, and the vertex-oracle skill.
2. First reference hashed (`ref2.py.v1`, kept):
   `f2315f3ec704392e92033faa414e22d110ca4c5787521db56b4b391916fc220d`, 2026-12-31T19:45:06Z.
3. After that: `probe/run033.py` and `probe/gen033.py` of the first prober.
4. Then the manual at `d56c4462ed2ff0238bd0e6feeeb50de5f5163f70` and its diff against `08d84e3`.
   The present `ref2.py` (`b8d72d05cf85acd7...`) follows that manual, with no contact with the tool: nothing
   had been compared with it. The field names and output shapes are now the manual's.
Never read: `fastpath.py`, `orchestration/tests/`, the handoff.

**Caveat.** The tool's author wrote the manual's answers to the first version's 17 questions
while looking at the code. So where those points agree in the comparison, it shows that the
manual and the code say the same thing. It does not show that two readers reached it
independently.

## Running
    orchestration/capped python3 -I probe2.py FASTPATH_PY CHECK_BOARD_PY OUTDIR [--seconds N]
    orchestration/capped python3 -I probe2.py FASTPATH_PY CHECK_BOARD_PY OUTDIR --self-check
Exit 0 agreement, 1 disagreement, 2 could not run. All four `.py` files must be in one folder.
`FASTPATH_PY` and `CHECK_BOARD_PY` are copied into sandboxes under OUTDIR, each with its own
board and store; nothing beside them is needed. OUTDIR must not lie in a git checkout. Both
calls need `VERTEX_SECONDS=900`. In `--self-check`, `--seconds` is the limit for each fault.

**The clock.** The manual documents no way to set it. The tool is run as `__main__` in a forked
process with `time.time` and `time.time_ns` replaced. Calibration shows that the replacement
decides a lease, or the run ends with 2. A few commands also run as real processes under the
real clock.

## The first version's 17 points, against d56c446 (line numbers there)
| # | Point | Now |
|---|---|---|
| 1 | claim out of the plan's order | decided, L257-262: judged against what is held |
| 2 | working states, parked claim | decided, L323 |
| 3 | `--ttl`, length of a renewal | decided, L56 and L367: `claim` alone; the claim's own length |
| 4 | `--slots` | decided, L56 and L164: `plan` alone |
| 5 | field names, BLOCKED gate | decided, L58-105. Small remainders below |
| 6 | where the board is read | decided, L45-51 |
| 7 | naming an open task with a claim | decided, L178 |
| 8 | short, upper-case, 64-digit SHAs | decided, L305: refused |
| 9 | `--next-head` | decided, L305-309 |
| 10 | refused event's key; characters of a key | decided, L353 and L357 |
| 11 | unreadable board | decided, L49: `event`, `recover`, `gate` do not read it |
| 12 | doubled job, empty inventory | decided, L482: block |
| 13 | `is_code`, blank reason, `second_computation` | decided, L486 |
| 14 | empty later list; unlisted board objects | decided, L481. **`<task>-.md` stays open on purpose**: either |
| 15 | other files of the two skills | decided, L484: the caller's to mark |
| 16 | empty `changed_files`; bad head | decided, L508: one issue only |
| 17 | 0-byte store, store with no tables | decided, L276 |

## Still open or unclear (not guessed)
- L89: what `lanes.in_use` counts. Held lanes, with or without the tasks just planned: either is
  taken, and `free` must be `limit - in_use` (or 0 if that is negative).
- L94: what the numbers under `status`'s `board` count. Only their names and type are checked.
- L104: what `owner` of a claim holds (the worker, presumably). Only the field is checked.
  Whether released claims are listed or counted in `claims_by_status`: they are passed over.
- L109: how many `recovery_required` entries one `recover --mark` writes: one a parked claim, or
  one a run, is taken.
- L175: the separator in `allowed_paths overlap` "and a task's id". The text must start so and
  name that task and no other.
- L52-55 against L65: whether a command that needs `--state` and lacks it is a refusal or a usage
  error. Either form, exit 2.
- L164 against L65: `plan --slots 0` is "refused"; it is held to the refusal line, not a usage
  message. A usage message there would be reported, and is then the manual's to settle.
- L481: a verdict SHA that is no full SHA, with good later commits: either.
- L484 and L508: line 6 when `authors` is malformed: either.

## Cases and counts
Self-test (the wrapped reference, `refcli.py`, as the tool; Python 3.12.14): no fault, 300
sequences, 1,200 gate cases and 600 boards with no disagreement; all 43 planted faults flagged.
They are the 16 of the first version's kinds plus one or more for each newly decided rule that
changes a result (the names are `FAULTS` in `probe2.py`). Not planted: where the board is read
from, and which commands read it.

One normal run with the wrapped reference: 1,700 sequences (51,627 steps, 153,475 commands),
40,000 gate cases, 6,000 boards, 0 disagreements, 383 s, 123 s per 1,000 sequences on 4 workers.
CI prints its own counts.

| Point | Count in that run |
|---|---|
| claim of a ready task out of the plan's order, accepted / refused | 1,995 / 3,891 |
| `new_revision`, `reconcile_required`, `renew` on a parked claim (all refused) | 643 / 633 / 669 |
| the same three, accepted, in each working state | leased 123/245/1,522, testing 95/89/228, rework 1,274/394/344, review 90/145/251, verification 91/77/191 |
| a refused event's key sent again, same event / another | 924 / 1,155 |
| lease renewed by the claim's own length (not 600) | 6,834 |
| `--ttl` or `--slots` on a command that does not take it | 555 |
| claim with a head or base that is no full SHA | about 950 |
| `--next-head` missing / equal / no full SHA / with another event | 120 / 304 / 225 / 228 |
| keys: each of 21 odd kinds | 150 to 190 each |
| overlap naming an open task met only through stored paths | 144 |
| ready tasks only one of stored paths / board paths meets | 6,976 |
| keys used again: same claim / later claim same epoch / new epoch / another task / old token | 4,975 / 624 / 1,059 / 204 / 1,213 |
| claims accepted / refused | 5,496 / 5,122 |
| queued for: no free lane / blocker / overlap / two failed rounds | 53,391 / 26,803 / 21,818 / 10,357 |

Also covered: `validate` on every kind in the manual's table, cycles, duplicate and unknown ids,
chains of 255 to 258, with `check_board.py` run on every board; `--board`, and a decoy board in
the current directory; boards that `event`, `recover` and `gate` must not read; `--state`
placement; foreign, empty and 0-byte store files; a store the tool made itself (mode,
application id, append-only events, altered copies); success, refusal and usage forms; no token
printed except by `claim`; board files unchanged; sizes 5,000, 20,000, 80,000.

The altered-store cases were tried only against a small SQLite stand-in, for the earlier
version: the wrapped reference's store is not SQLite, so the self-test skips them.

In the size check the wrapped reference itself times out on "one task, many paths" at 20,000 and
up (its overlap is quadratic). A timeout is printed, not counted as a disagreement.

**Time here:** self-check about 4 minutes, comparison about 6.5; more on a slower runner.

## What the generator cannot produce
Concurrent processes and lock timeouts; a crash mid-transaction; network file systems; symlinks;
other locales; a clock that jumps backwards; sizes above 80,000; non-ASCII task ids; a NUL in an
argument; ids or paths with a line break; abbreviated option names; `--state` edge spellings.
Not compared: refusal and warning wording, the text of a gate issue, `not_available`'s
contents, the numbers under `status`'s `board`.

## CI job
`BRANCH` is the final head; the probe's commit adds only `probe-033/` and the workflow.

The whole job is in `ci-job.yml`:

```yaml
permissions:
  contents: read

jobs:
  fastpath-probe2:
    name: Fast path, second computation (probe)
    runs-on: ubuntu-24.04
    timeout-minutes: 45
    env:
      BRANCH: d56c4462ed2ff0238bd0e6feeeb50de5f5163f70   # set to the final head
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
          ref: ${{ github.event.pull_request.head.sha }}
          fetch-depth: 0
      - name: What runs, and on what
        run: |
          python3 --version
          python3 -I -c 'import sqlite3; print("SQLite", sqlite3.sqlite_version)'
          git show --no-patch --format='probe  %H %s' HEAD
          git show --no-patch --format='branch %H %s' "$BRANCH"
          git merge-base --is-ancestor "$BRANCH" HEAD
          test -z "$(git diff --name-only "$BRANCH" HEAD -- . ':!probe-033' ':!.github/workflows/ci.yml')"
          (cd probe-033/prober && sha256sum -c SHA256SUMS)
          git worktree add -q --detach "$RUNNER_TEMP/branch" "$BRANCH"
      - name: The planted faults are flagged
        run: |
          VERTEX_SECONDS=900 orchestration/capped python3 -I probe-033/prober/probe2.py \
            "$RUNNER_TEMP/branch/orchestration/fastpath.py" \
            "$RUNNER_TEMP/branch/orchestration/check_board.py" "$(mktemp -d)" --self-check --seconds 90
      - name: The comparison
        if: success() || failure()
        run: |
          VERTEX_SECONDS=900 orchestration/capped python3 -I probe-033/prober/probe2.py \
            "$RUNNER_TEMP/branch/orchestration/fastpath.py" \
            "$RUNNER_TEMP/branch/orchestration/check_board.py" "$(mktemp -d)"
```

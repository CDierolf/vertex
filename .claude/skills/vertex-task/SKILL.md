---
name: vertex-task
description: How a Vertex board task is implemented - worktree and branch, reading the contract, tests written before code, the handoff and the commit. Use it when implementing or fixing anything on a task branch.
---
# Implementing a task

## The contract
The task's object in `orchestration/tasks/board.json` is the contract: `acceptance` is what must be demonstrated, `allowed_paths` is where you may write. Beyond those paths you may write only the task's handoff under `docs/handoffs/` and the task's own board object. Needing more is a finding to report, not a liberty to take.

The interfaces you depend on are the ones merged on `main`. Read their module documentation and tests; a handoff tells you what its author intended, the code tells you what is there.

## Order of work
1. **Read**: the specification sections and accepted decisions the task implements. List what they do not decide before you start, not after.
2. **Expected results first**: write the tests with their expected output by hand, from the specification. A golden text typed before the code exists is evidence; one pasted from the program's output is a snapshot of whatever the program does.
3. **See them fail**, for the right reason.
4. **Implement** the smallest thing that passes. Functions under about fifty lines, files under eight hundred, no nesting past four levels, errors handled where they arise.
5. **Edges**: every limit at the limit, one below and one above; empty input; the largest input the earlier stages let through; every way the input can be malformed at this stage's boundary.
6. **Size**: measure time and peak memory at three sizes a factor of four apart for each shape the code handles. Growth faster than the input is a defect or a documented limitation with numbers, never a surprise for the reviewer.
7. **Depth**: nothing recurses on the input unless an earlier stage bounds the depth, and then a test runs the deepest accepted input on a small stack.

## Rules that hold everywhere
- No external crates, no `unsafe`, no `unwrap` or `expect` on anything an input can reach. A broken promise of an earlier stage is a panic with a message that names the promise.
- Run built code only through `orchestration/capped`; run `orchestration/checks.sh` before calling a revision finished.
- Correctness before speed: no optimisation without a measurement that asks for it.

## The handoff
Copy `docs/handoffs/TEMPLATE.md` to `docs/handoffs/VTX-NNN-<slug>.md` and fill every heading. It must let a reviewer who has read nothing else know: what the interface is; each decision and whether it is accepted or proposed; the exact commands run and what they printed; what was measured, with numbers; what was not done; and every finding of the mutation run, the prober and the reviewer with its disposition. State what you did not verify as unverified.

## Commits
`git -c user.name="Claude Opcode" commit`, message `<type>: VTX-NNN <what changed>`, type one of feat, fix, refactor, docs, test, chore, perf, ci. No attribution trailers. New commits only: never amend, rebase or force what has been pushed.

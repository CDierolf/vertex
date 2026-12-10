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
- No external crates, no `unwrap` or `expect` on anything an input can reach. A broken promise of an earlier stage is a panic with a message that names the promise.
- No `unsafe`, with the one exception ADR-0011 accepted (X3, `docs/decisions/0011-file-size-limit.md`): the crate `vertex-xfsz` under `tools/cli/xfsz/` holds one function, `ignore_file_size_signal`, whose one `unsafe` call is `signal(SIGXFSZ, SIG_IGN)`, and `main` of the `vertex` command begins with a call of it. Until VTX-025's code lands there is no such crate and no `unsafe` at all. Every other crate keeps `forbid(unsafe_code)` from the workspace's lint table. Any other `unsafe` needs a decision of its own, through `.claude/skills/vertex-rfc/SKILL.md`, before it is written.
- X3 brings rules for every Rust source and manifest in the repository, which a test in `tools/cli/tests/` checks once VTX-025's code lands. The rules on Rust sources read the code with comments and literals set aside: a word in a comment or a string is not refused. Write to them now:
  - in Rust sources the keyword `unsafe` and the identifier `unsafe_code` occur only in the exception, so no source carries `#![forbid(unsafe_code)]` either: the workspace's table already forbids it;
  - the identifiers `asm`, `global_asm`, `naked_asm`, `include` and `macro_export` occur nowhere in Rust sources, as ordinary names too: no module, function or variable is called `asm` or `include`;
  - `path` and `doc` occur in no attribute, `cfg_attr` included, so no `#[path]` and no `#[doc(hidden)]`;
  - every manifest except the exception's takes `[lints] workspace = true`, the exception's lint table is the workspace's with `unsafe_code = "deny"`, and the root keeps `unsafe_code = "forbid"`;
  - no manifest declares a build script or a proc-macro crate, no package has a `build.rs` at its root, and there is no `.cargo/config.toml` or `.cargo/config` anywhere in the repository;
  - every code fence in a doc comment is tagged `text`, there is no indented code block as CommonMark reads one, and there is no block doc comment.

  Once the call exists, the test also checks that `main` of the `vertex` command begins with it: nothing is put before the call of `ignore_file_size_signal`.

  A task that needs any of these changed must have the test file in its `allowed_paths`, and having it there is not enough. Adding a spelling to what the test refuses is an ordinary reviewed change. Narrowing or removing a rule amends X3, an answer of the first row of `.claude/skills/vertex-rfc/SKILL.md`: it needs a guardian's report, a reviewer agent's approval and the owner told, and the record's probes are run again against the changed test. Stop and report to the coordinator instead of narrowing a rule in a task's own pull request.

  These rules and `forbid` are tripwires against an addition nobody meant or nobody read. They are not a proof: what stands against `unsafe` reached another way is review (ADR-0011, "What `forbid` and the check are").
- Run built code only through `orchestration/capped`; run `orchestration/checks.sh` before calling a revision finished.
- Correctness before speed: no optimisation without a measurement that asks for it.

## The handoff
Copy `docs/handoffs/TEMPLATE.md` to `docs/handoffs/VTX-NNN-<slug>.md` and fill every heading. It must let a reviewer who has read nothing else know: what the interface is; each decision and whether it is accepted or proposed; the exact commands run and what they printed; what was measured, with numbers; what was not done; and every finding of the mutation run, the prober and the reviewer with its disposition. State what you did not verify as unverified.

## Commits
`git -c user.name="Claude Opcode" commit`, message `<type>: VTX-NNN <what changed>`, type one of feat, fix, refactor, docs, test, chore, perf, ci. No attribution trailers. New commits only: never amend, rebase or force what has been pushed.

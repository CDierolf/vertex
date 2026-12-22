---
name: vertex-review
description: How a Vertex pull request is reviewed by a reviewer agent and how that review is recorded - briefing without leading, what to attack in compiler code, the verdict format, dispositions and re-review. Use it when reviewing a revision or when dispatching and recording a review.
---
# Reviewing a revision

The standard is `CODE_REVIEW.md`: severities P0 to P4, the evidence a finding needs, the life of a finding, and what counts as a false positive. This page is how that standard is applied here.

## What this review is, and is called
The reviewer is a Claude agent with a fresh context that did not write the change. What its review is depends on who wrote the change (`GOVERNANCE.md`, "Review and merge"):
- **Claude wrote it**: a same-vendor agent review. A fresh context removes the author's assumptions; it does not remove the blind spots the model shares with the author. Every record of it says **"Claude reviewer agent: same-vendor agent review"**. It prepares the change for ChatGPT's cross-vendor review and never replaces it.
- **ChatGPT wrote it**: the cross-vendor review, recorded as **"Claude reviewer agent: cross-vendor review"**.

No review is called independent.

## For the coordinator: the brief
Give the reviewer: the pull request number, the exact SHA, the base, the task ID, and where the specification and handoff are. List what other agents already covered so that it spends its effort elsewhere. Do not give it your opinion of the change, the author's reasoning beyond what the handoff says, or the verdict you expect: a reviewer handed a conclusion returns it.

The reviewer is never the agent that wrote the change, and never an agent continued from the author's context.

## For the reviewer: where defects are in a compiler
- **Meaning**: for each construct, the specification's sentence against what the code does. Wrapping, overflow, division and remainder at the extremes, evaluation order, short circuits, the scope of names, what traps and with which status.
- **Boundaries between stages**: what does this stage assume that the stage before does not actually promise? What does it promise that the next stage will rely on?
- **Malformed input** at this stage's own boundary: it must be rejected with a diagnostic at the right position, never panic, never be accepted.
- **Limits**: at, below and above every one; and whether anything is limited that the specification does not limit.
- **Size and depth**: growth faster than the input; recursion on input; allocation on malformed input.
- **Determinism**: the same input gives the same output and the same diagnostics in the same order.
- **Native code, when present**: encodings against the manual and not against the encoder's own tests, stack alignment at every call, registers that live across calls, branch distances, the ELF header fields against the specification of the format. Run what is built and compare what it does, never only that it runs.
- **`unsafe`, by any route**: the workspace forbids it, with the one exception ADR-0011 accepted, the `unsafe` and the one `global_asm!` its X3 lists in the crate `vertex-xfsz`, as ADR-0012's W4 and ADR-0017's U1 amend it (`.claude/skills/vertex-task/SKILL.md`, "Rules that hold everywhere"), and a test of the sources that runs on every revision (`tools/cli/tests/unsafe_exception.rs`). `forbid` and that test are tripwires against an addition nobody meant or nobody read, and review is what stands against a route they do not name (`docs/decisions/0011-file-size-limit.md`, "What `forbid` and the check are"). Read every change for code reached another way:
  - a macro defined in one crate and used in another, whose expansion the using crate's `forbid` does not see;
  - an alias or re-export of `asm!`, `global_asm!`, `naked_asm!` or `include!`, and `#[path]`, bare or inside `cfg_attr`;
  - a doc comment that rustdoc would compile as a test;
  - a build script, a proc-macro crate, a new dependency, a `.cargo/` configuration, a new lint table, or a manifest that stops taking the workspace's lints;
  - a lint level lowered by an attribute or by a flag in CI, `orchestration/` or the environment (`--cap-lints`, `-A`, `--force-warn`, `RUSTFLAGS`), and arguments passed to the linker;
  - a change to the test of the sources itself, which is `tools/cli/tests/unsafe_exception.rs` with `tools/cli/tests/source_rules/` and `tools/cli/tests/common/`, the helpers every test of the command compiles in: a test added to any of them can end the process with a result line of its own, and the checks read that line. Likewise a change to the exception's pinned text or pinned manifest, or to what comes before the call in `main` of the command;
  - the routes the record names as not stopped by the test, which pass every check and are review's alone to stop:
    - an attribute that a macro assembles from its arguments, `#$g` called with `[path = "x.txt"]`, or a macro that takes the `#` itself as an argument: it loads as a module a file the test does not read. The `doc` forms make a doctest, which `orchestration/check_doctests.sh` refuses;
    - a `[workspace]` in a manifest below the root, whose package takes that workspace's lints and not this one's;
    - a dependency on a registry or a git repository, which `--locked` refuses only if `Cargo.lock` does not change with it;
    - a change to `orchestration/check_before_cargo.sh`, `orchestration/check_sources_test.sh`, `orchestration/check_doctests.sh`, `orchestration/checks.sh`, `orchestration/capped` (through which `checks.sh` runs two of them) or CI's steps and environment: a Cargo configuration, a toolchain file or a manifest can keep the test of the sources from running or from refusing, and those checks are all that notices; rustdoc's count of doctests is the second reading of what item 4 of the test reads (ADR-0011, "What happens when the test is not run"). Say in the verdict whether the change removes or weakens any of them; a step that runs rustup, rustc or Cargo, put before the check before Cargo, weakens it, even when the step adds a check, and so does a step anywhere that writes something Cargo or rustup reads later, other than Cargo's own build output, or a Cargo step that loses its `--locked`. One that does is an amendment of X3 of ADR-0011, a first-row answer: it merges only with a guardian's report and the owner told as well as your approval, and with the inputs that check was made for tried against the changed check, with the output kept; the record lists them there. Where you cannot say, treat it as one;
    - any file the test does not read that rustc or Cargo can still be brought to compile: the record does not claim that the files the test reads are all that is compiled. The reviews of pull request #61 found five inputs that passed the test and every other check after the mutation checks had passed it, some in files the test did not read and some in files it misread; they are refused now, and the kind is not exhausted.

  The list is what earlier reviews found, not all there is: the record expects more routes than it names.
- **Tests**: would each one fail if the code were wrong? A test that restates the implementation proves nothing.
- **The handoff**: every number and count in it.

## The verdict
The form in `.claude/agents/vertex-reviewer.md`. The approval is of one SHA. Any later commit that changes code is reviewed again; a commit that changes only the task's board object or its handoff needs the reviewer to confirm exactly that from the diff.

## For the coordinator: the record
1. Post the verdict on the pull request unedited, headed: `**Claude reviewer agent: same-vendor agent review of <SHA>**`. For a change ChatGPT wrote, submit it instead as a formal GitHub review of that SHA, headed `**Claude reviewer agent: cross-vendor review of <SHA>**`: approve only on an approving verdict, and keep what it covered, ran and only read.
2. Verify every finding yourself before acting. Then one of: fixed in `<commit>` with a test that fails without the fix; disputed, with evidence; false positive, with the reason the finding was wrong; deferred or accepted, only where `CODE_REVIEW.md` section 15 allows. Never change correct code to satisfy a reviewer, and never weaken a test to pass.
3. Two rounds of rebuttal without agreement go to the owner.
4. For a change Claude wrote, then ask ChatGPT for its cross-vendor review of the same SHA, a formal GitHub review from `vertex-chatgpt-bot[bot]`, and treat its findings as in 2 and 3. A complaint about how either side reviews goes in the grievance register (`CODE_REVIEW.md` section 14).
5. The findings and their dispositions go into the handoff and, at merge, into the task's `review` field on the board.

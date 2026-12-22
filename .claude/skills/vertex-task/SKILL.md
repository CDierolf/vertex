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
- No `unsafe`, with the one exception ADR-0011 accepted (X3, `docs/decisions/0011-file-size-limit.md`, as ADR-0012's W4 and ADR-0017's U1 amend it): the crate `vertex-xfsz` under `tools/cli/xfsz/` holds `ignore_file_size_signal`, the command's start and, once VTX-035's implementing step merges, the entry point of the statically linked command, with no `unsafe` and no `global_asm!` but what X3 lists, and `main` of the `vertex` command begins with a call of `ignore_file_size_signal`. Every other crate keeps `forbid(unsafe_code)` from the workspace's lint table. Any other `unsafe` needs a decision of its own, through `.claude/skills/vertex-rfc/SKILL.md`, before it is written.
- X3 brings rules for every Rust source and manifest in the repository, which a test checks on every revision (`tools/cli/tests/unsafe_exception.rs`, with `tools/cli/tests/source_rules/`; its binary also compiles `tools/cli/tests/common/`, the helpers of every test of the command, so a change to a helper is reviewed as a change to that test). The lines below are summaries for writing code; the record's wording decides (ADR-0011, "What `forbid` and the check are", items 1 to 7, and "Consequences and risks", where each rule stands with its cost), and the test is what runs:
  - in Rust sources, outside comments and literals, the keyword `unsafe` and the identifier `unsafe_code` occur only in the exception, so no source carries `#![forbid(unsafe_code)]` either: the workspace's table already forbids it. `r#unsafe` is counted as the keyword;
  - outside comments and literals, the identifier `link_section` occurs only in the exception, once; so does `global_asm` once VTX-035's implementing step merges, and until then it occurs nowhere; the identifiers `asm`, `naked_asm`, `include`, `macro_export`, `no_mangle` and `export_name` occur nowhere in Rust sources, as ordinary names too: no module, function or variable is called `asm` or `include`, while a comment or a string may hold the word;
  - outside comments and literals, `path` and `doc` occur in no attribute, `cfg_attr` included, so no `#[path]` and no `#[doc(hidden)]`; and no attribute holds a macro's metavariable (`$`), so no `macro_rules!` passes an attribute through one, as `$(#[$m])*` does;
  - every manifest except the exception's takes `[lints] workspace = true`, the exception's lint table is the workspace's with `unsafe_code = "deny"`, and the root keeps `unsafe_code = "forbid"`;
  - no manifest declares a build script or a proc-macro crate, no package has a `build.rs` at its root, and there is no `.cargo/config.toml` or `.cargo/config` anywhere in the repository;
  - the exception's source and its manifest, `tools/cli/xfsz/Cargo.toml`, equal the test's copies byte for byte (`tools/cli/tests/source_rules/pinned.rs`). A change to the root's `[workspace.lints]` therefore needs the exception's manifest and that copy changed with it;
  - no manifest has a `[project]` table. In every manifest but the exception's, a target's `path` (`[lib]`, `[[bin]]`, `[[example]]`, `[[test]]`, `[[bench]]`) ends in `.rs`, does not begin with `/`, and has no segment `..`, `target` or `.git`; and every path by which a manifest names a package (a dependency's `path` in any table, a `[patch]` or `[replace]` entry's, a workspace member, `package.workspace`) leads to a manifest inside the repository and outside the root's `target/` and `.git/`, without `/` at its start and without `*`, `?` or `[`, so no glob in `members`;
  - no Rust source lies directly in the repository's root, and no file named `rust-toolchain` or `rust-toolchain.toml` lies anywhere in it;
  - no Rust source begins with a byte-order mark or with a shebang line (`#!` not followed by `[`);
  - there is no symbolic link anywhere in the repository, and every file and directory name is UTF-8;
  - a manifest is TOML 1.0, nested no deeper than 128, counting each key and each array;
  - doc comments are line comments, `///` or `//!`, never block ones, each line with text beginning with one space after the marker, and no tab anywhere in one. A code fence is tagged exactly `text`, is not opened on a list marker's line, and is closed in the same run of doc lines. Outside a fence, no line of a doc comment begins with `<` or `>`. A line indented four columns or more is refused unless it comes straight after a plain line of its run, one that begins with a letter or with a backtick that opens no fence, or stands inside a `text` fence. A doc comment split by an attribute is read as two. The record's item 4 has the rest;
  - in `tools/cli/src/main.rs`, `fn main` begins with the call of `vertex_xfsz::ignore_file_size_signal`, with nothing before it; `main`, `vertex_xfsz` and `ignore_file_size_signal` occur once each there, and the last two in no other source but the exception; of the package's `[[bin]]` entries exactly one is named `vertex`, and its path is `src/main.rs`.

  A task that needs any of these changed must have the test file in its `allowed_paths`, and having it there is not enough. Adding a spelling to what the test refuses is an ordinary reviewed change. Narrowing or removing a rule amends X3, an answer of the first row of `.claude/skills/vertex-rfc/SKILL.md`: it needs a guardian's report, a reviewer agent's approval and the owner told, and the record's probes are run again against the changed test. Stop and report to the coordinator instead of narrowing a rule on your own.

  These rules and `forbid` are tripwires against an addition nobody meant or nobody read. They are not a proof: the project does not claim that the files the test reads are all that rustc and Cargo compile, and what stands against `unsafe` reached another way is review (ADR-0011, "What `forbid` and the check are", which names the routes the test does not stop).
- Run built code only through `orchestration/capped`; run `orchestration/checks.sh` before calling a revision finished.
- Correctness before speed: no optimisation without a measurement that asks for it.

## The handoff
Copy `docs/handoffs/TEMPLATE.md` to `docs/handoffs/VTX-NNN-<slug>.md` and fill every heading. It must let a reviewer who has read nothing else know: what the interface is; each decision and whether it is accepted or proposed; the exact commands run and what they printed; what was measured, with numbers; what was not done; and every finding of the mutation run, the prober and the reviewer with its disposition. State what you did not verify as unverified.

## Commits
`git -c user.name="Claude Opcode" commit`, message `<type>: VTX-NNN <what changed>`, type one of feat, fix, refactor, docs, test, chore, perf, ci. No attribution trailers. New commits only: never amend, rebase or force what has been pushed.

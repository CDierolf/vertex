# Engineering handoff — VTX-010, compiler CLI integration

Task ID: VTX-010
Primary: Claude (implementer agent)
Reviewer: Claude reviewer agent (a same-vendor agent review, not an independent one)
Branch: `feat/VTX-010-cli`
Base SHA: `1252f9f` (`origin/main` when the task started)
Head SHA: see `orchestration/tasks/board.json`, field `head_sha` of VTX-010 (`176dbef`, the reviewed and merged head); the last commit of code and tests is `0e67d5b`
Tests-first SHA: `633e08e`
Status: done, merged as `c683e7d`. What follows in this line is the state at review. The coordinator merged `main` into the branch (`a838ef6`) and set the board object (`6018ab4`). This revision adds the follow-up: the gaps of a second mutation run, and a race in VTX-009's harness that CI found on this branch. A later revision adds the coordinator's run of the mutation list and a probe written from the specification.

## Scope and acceptance criteria
Board: "vertex check and build; diagnostic failures leave no new artifact; direct ELF output."

The task is the `vertex` command in `tools/cli/`. It runs `lexer::lex`, `parser::parse` and `semantic::check`, then for `build` also `ir::lower::lower`, `ir::verify` and `codegen::elf::executable`. It also implements Z2 to Z4 of ADR-0009 and that record's validation list for VTX-010.

## Specification and ADR references
- `docs/specification/language-v0.1.md`:
  - 2.1, the limit;
  - 6.1, the commands and the output;
  - 6.2, the diagnostics and "Escapes in a diagnostic";
  - 6.3, the exit statuses.
- ADR-0006 O1 to O8, with its amendment on escapes.
- ADR-0009 Z1 to Z5, with its "Validation" list and the table of largest encodings under "Context".

## Implementation and files changed
**Order of work.** This is in `tools/cli/src/lib.rs`, in the crate documentation:
1. Parse the command line.
2. Read at most one byte more than the limit.
3. Run the four phases, through one function for both commands.
4. For `build` only: lower, verify and generate the executable in memory.
5. Write the executable to a temporary file and rename it over the output.

Nothing touches the output path before step 5. A rejected program therefore exits 1 whatever `-o` names (O7).

**Where the size check lives: in the compiler, not the command.**
- `compiler/lexer/mod.rs` has `pub const MAX_SOURCE_BYTES`. Its `decode` rejects a longer input with `source-too-large` at 1:1 before looking at any byte, and that is the only diagnostic.
- Why there: spec 2.1 and 6.2 make the limit part of the language and of phase 1 (decoding). Every user of the library gets the check, and `check` and `build` agree on it because both go through the same `front_end`.
- The command's part is in `tools/cli/src/source.rs`: it reads `take(MAX_SOURCE_BYTES + 1)`. A sparse file of 1 TiB, or a pipe that never ends, therefore costs 16 MiB + 1 byte, and the lexer sees enough to reject it.

**Where the panic boundary lives: `vertex_cli::run`.**
- It installs a panic hook that writes exactly one line, `vertex: internal error: <message> (<file>:<line>)`, escaped.
- It runs steps 1 to 5 on one worker thread with a 16 MiB stack and joins it. A panic unwinds the thread, so the temporary file's `Drop` removes it, and `join` gives `Err`, which becomes status 3.
- Why a thread and not `catch_unwind`:
  - It also gives the work a stack that does not depend on `ulimit -s` or on `RUST_MIN_STACK`, the default stack of a new thread. `tests/depth.rs` builds the deepest accepted programs with `ulimit -s 256` and `RUST_MIN_STACK=65536`.
  - What that test pins is "enough for the deepest accepted program, whatever the process limit and the default". By mutation at `7d9aff1`, a worker stack of 64, 256 or 512 KiB fails it, and so does setting no stack size at all; 1 MiB and 3 MiB pass. The 16 MiB is a margin above that and is not pinned: the parser accepts no deeper program.
  - `join` catches every unwinding panic without `UnwindSafe` bounds.
- The boundary rests on unwinding, so `#[cfg(panic = "abort")] compile_error!` refuses an abort build. The workspace has no `[profile]` that sets abort.

**Files.**
- `tools/cli/src/`:
  - `lib.rs`: `run`, `Status`, the hook, steps 1 to 5.
  - `arguments.rs`: the two forms.
  - `source.rs`: the bounded read.
  - `pipeline.rs`:
    - `Pipeline`, the fn-pointer seam that lets tests stand in a compiler that panics or fails after checking;
    - `check`, `build` and `generate`;
    - the text of a verification failure, which carries the source position of its first problem.
  - `output.rs` and `output/tests.rs`: the temporary file and the rename.
  - `report.rs`: every line written, all of them to standard error.
  - `main.rs`: three lines.
- `tools/cli/Cargo.toml`: a `[lib]` target and the dependency on `vertex-compiler`.
- `tools/cli/tests/`:
  - `common/mod.rs`;
  - `usage.rs`, `check.rs`, `build.rs`, `output.rs`, `limit.rs`, `streams.rs`, `internal.rs`, `depth.rs`;
  - `escapes.rs` and `agreement.rs`, the second computation.
  - `cli.rs`, the stub's test, is deleted.
- `compiler/lexer/mod.rs` and `compiler/lexer/limit_tests.rs`: the limit.
- `compiler/diagnostics/mod.rs`: `escape_path` is now public, and `escape_message` is new. The command escapes its own lines with them.
- `compiler/codegen/x86_64/bound.rs` (test only): the premises and the bound of ADR-0009.
- `compiler/codegen/x86_64/density.rs` (test only): the densest known lines and the lowering generator's programs.
- `compiler/codegen/x86_64/mod.rs`: declarations of the two test modules.
- `compiler/codegen/elf/end_to_end/differential.rs`: VTX-009's 8,000 random programs are each also held to the bound.
- `compiler/ir/lower/{mod.rs,tests/mod.rs,tests/random.rs}`: the lowering tests are `pub(crate)`, and `random::programs(seed, count)` is new, so that `density.rs` can use the generator. These are test-only changes.
- **Outside the allowed paths:** `Cargo.lock`, 3 lines, records that `vertex-cli` depends on `vertex-compiler`. `--locked` builds need it, and no other change is in it.

## Decisions (accepted vs proposed)
**Accepted: they follow from the specification or a record.**
- **Exit statuses (6.3).** A verification failure and a code-generation refusal are status 3 (Z4). A panic is status 3, never 101.
- **The temporary file (O1, O2, O3).**
  - It is in the output's directory, or `.` when the output has no directory part.
  - It is created with `O_CREAT|O_EXCL` and mode 0777 less the umask, written, `sync_all`ed, then renamed over the output. The rename is the only operation on the output path.
  - It is removed on every failure path, including a panic, as best effort.
- **The source is read whole before any phase.** It is opened once. A source path that is a directory, missing, unreadable, or a dangling link gives status 2.
- **Diagnostics are written in full and before anything about the output (O5, O7).** `check` and `build` produce them with the same function.

**Proposed: the specification does not decide these. The conservative reading is implemented, and each comes with its question.**
1. **The command line is exactly the two forms of 6.1, in that order.**
   - These are usage errors with status 2: `-o` before the source, `-oFILE`, `--output`, a repeated `-o`, extra operands, `--help`, `-h`, `--version`, and an empty or unknown command.
   - Question: may a v0.1 compiler accept other spellings or orders, or give `--help` status 0?
2. **An operand that begins with `-` is a usage error**, both as a source and as an output (`-`, `--`, `-x.vtx`). `./-x.vtx` works.
   - Question: should `-` mean standard input or output, or should such a path be accepted as it is?
3. **The format of the lines that are not diagnostics.**
   - A usage error is `vertex: <problem>`, then the two usage lines of 6.1.
   - An I/O error is one line: `vertex: <path>: cannot read the source: <reason>` or `vertex: <path>: cannot write the output: <reason>`.
   - An internal error is one line: `vertex: internal error: <text>`.
   - Paths are escaped as a header's path. Reasons and texts are escaped as a message, so a backslash is kept. An argument that is not UTF-8 appears as `\x{hh}`.
   - Question: are these lines normative, and should 6.2's escapes be specified for them?
4. **Every diagnostic of the failing phase is written, with no cap.** O5 allows more than one. A source of 16 MiB of `@` writes 16,777,216 lines; see the measurements.
   - Question: should the number of diagnostics be capped?
5. **An output path that names no file is status 2, after the phases, and nothing is created.** Such paths are `""`, `.`, `x/..`, `x/.` and `out/`. They are reported as an output that cannot be written, because O7 forbids any error about the output before the phases pass.
   - Question: is this "bad arguments" or "an output that cannot be written"? The status is 2 either way; only the time of the report differs.
6. **An output equal to the source path is allowed.** The source is read first, then replaced by the executable.
   - Question: should `build` refuse it?
7. **The temporary file's name** is `.vertex-<pid>-<16 hex digits>.tmp`. The digits are a SipHash keyed by the standard library's OS-seeded `RandomState`. At most 64 names are tried; if all exist, the status is 2.
   - Question: none from the specification; recorded for review.
8. **`sync_all` before the rename.** O2 excludes a system crash. The call is kept so that a write error reported late (NFS, quotas) fails the build before the old output is replaced. It costs the time of an fsync of the executable.
   - Question: is that cost wanted?
9. **The work runs on a 16 MiB thread.** If that thread cannot be started, the status is 3 with one line; `depth.rs` tests this with `ulimit -p 1`. Running out of memory, or a stack overflow, aborts the process: 6.3 leaves out of memory unspecified, and the depth test shows that no accepted program overflows.
   - Question: is a failure to start the thread internal (3) or I/O (2)?
10. **A write to standard error that fails is not an error.** Writing stops at the first failure and the status is the one the command was about to return. Rust ignores SIGPIPE, so a reader that has gone gives EPIPE, not a signal. A full pipe blocks like any write.
    - Question: 6.3 has no status for "the diagnostics could not be written". Is "unchanged" right?

**Gaps in the specification.** These are the questions above, plus two:
- 6.3 says nothing about `check` or `build` when standard error cannot be written.
- O4 specifies escapes only for diagnostic headers and messages, not for the command's other lines.

Three more, from the probe below. The command's behaviour in each is the conservative reading; none is among the ten above:
- 6.2 puts an invalid encoding at "the first byte at which the source stops being valid UTF-8". When the lead byte is valid and a later byte is not (`C3 28`, `E2 82` at the end of the file, `ED A0 80`, `F0 80 80 80`), that could be the lead byte or the byte after it. The lexer, not this task, decides it: it reports the lead byte.
- 6.1 says the output is executable "subject to the umask". The command creates it with mode 0777, so a umask that masks the execute bits (0177) gives an output that cannot be run. The specification does not say whether that is acceptable.
- `build <rejected source>` without `-o` is a usage error, status 2, and the source is not read. 6.3 does not say whether 1 or 2 comes first when both apply; item 1 above covers the form of the command line, not this order.

If any proposed decision is accepted, it may belong in 6.1 or 6.3 through `.claude/skills/vertex-rfc/SKILL.md`. I changed no specification text.

## Exact test commands and observed results
**Tests first, `633e08e`.** Every CLI test was run target by target with `orchestration/capped cargo test -p vertex-cli --locked --test <target>`:

| Target | Result at `633e08e` |
| --- | --- |
| `agreement` | 1 failed |
| `build` | 10 failed |
| `check` | 14 failed |
| `escapes` | 1 failed, 1 passed |
| `limit` | 6 failed, 1 ignored |
| `output` | 8 failed |
| `streams` | 3 failed |
| `usage` | 9 failed, 1 passed |
| `internal` | does not compile: no `vertex_cli` library yet |

- The two passes are the reference escaper's own test of the specification's examples, and `a_reader_of_standard_error_that_has_gone_does_not_change_the_status`, which the stub's status 2 already met.
- `cargo test -p vertex-compiler` did not compile there: `unresolved import super::MAX_SOURCE_BYTES`, from the lexer's limit tests.
- `bound.rs` and `density.rs` test code generation that already existed; they are premises, not new behaviour, and pass on it.

**`orchestration/checks.sh` at `0e67d5b`, a clean tree:**
```
pass  format
pass  lint
pass  test
      test result: ok. 26 passed; ...            (vertex-cli unit tests)
      test result: ok. 1 passed; ...  1.28s      (agreement)
      test result: ok. 10 passed; ...            (build)
      test result: ok. 14 passed; ...            (check)
      test result: ok. 2 passed; ...  0.07s      (depth)
      test result: ok. 2 passed; ...  0.40s      (escapes)
      test result: ok. 7 passed; ...             (internal)
      test result: ok. 6 passed; 0 failed; 1 ignored; ...  0.44s  (limit)
      test result: ok. 9 passed; ...             (output)
      test result: ok. 3 passed; ...  0.36s      (streams)
      test result: ok. 11 passed; ...            (usage)
      test result: ok. 395 passed; 0 failed; 1 ignored; ... 5.60s (compiler)
pass  documentation
pass  task board
pass  harness
revision 0e67d5b2a43dcd58bbb1b5308dc4a040554ba758
```
The labels in parentheses are mine; the script prints the lines in this order.

**The second computation.**
- `tests/escapes.rs` computes the escapes of 6.2 independently. It has its own UTF-8 well-formedness table (Unicode Table 3-7) and the table of escaped characters.
  - 400 random byte names are each run through `vertex check`, and the header's path is compared with the reference's.
  - Each escaped name must read back to its bytes, and no two may be equal.
  - Floors: at least 390 names and at least 100 `\x{hh}`.
- `tests/agreement.rs` runs 600 sources: 4 seeds, byte edits, and whole lines that only the checker rejects.
  - For each, `check` and `build` must give identical standard error and agreeing statuses.
  - The first header's kind and position must equal the in-process library pipeline's.
  - An accepted source's output file must be byte-identical to the library's image.
  - The directory must hold only the source afterwards.
  - Tally: 30 accepted; `syntax` 298, `invalid-token` 145, `duplicate-declaration` 32, `unknown-name` 21, `not-a-value` 14, `wrong-arity` 13, `immutable-assignment` 12, `not-a-function` 12, `integer-out-of-range` 9, `missing-return` 8, `missing-main` 3, `main-signature` 2, `type-mismatch` 1.
  - That is 13 of the 14 kinds. `source-too-large` is in `limit.rs`.
- **The bound of ADR-0009.**
  - `bound.rs` measures every item of the IR by the difference in function size against the record's table. It has 49 rows, and the premises equal the table:

    | Items | Largest encoding (code bytes) |
    | --- | --- |
    | literal, Boolean, `-` | 17 |
    | store, load | 14 |
    | kept operand | 28 |
    | `!` | 24 |
    | jump | 5 |
    | branch | 21 |
    | return | 12 |
    | start | 11 |
    | add, sub | 24 |
    | mul | 25 |
    | div | 73 |
    | rem | 69 |
    | comparisons | 31 |

  - Calls of 0 to 13 arguments measure 12, 19, 26, 33, 40, 47, 54, 76, 77, 92, 93, 108, 109 and 124 bytes, each within 26 + 8k.
  - The code outside `main` is 249 bytes, within the constant of 512.
  - `density.rs` holds the bound on these:
    - 36 dense shapes, including stack arguments, kept operands, `else if` chains and a chain of 4,000;
    - 4,000 programs of the lowering generator;
    - through `differential.rs`, VTX-009's 8,000 programs.

    The densest shape, `x=x/1/1…`, gives 44.37 code bytes per source byte. The most cells per source byte is 1.44, for a call of 200 literals and for `b&&b`.
- `examples/factorial.vtx` is built, exits 120, and is byte-identical to the library's image. Two builds are identical.

**Mutations, first run: 52**, by the implementer, with `orchestration/mutate.py` in a detached scratch worktree, since removed.

Lists:

| List | Run at | Tests | Mutations | First run |
| --- | --- | --- | --- | --- |
| command | `21f9bd3` | `-p vertex-cli` | 35 | 30 caught, 5 survived |
| lexer | `21f9bd3` | filter `lexer::` | 7 | 7 caught |
| code generator | `21f9bd3` | filter `codegen::x86_64::bound` | 3 | 3 caught |
| order and classification | `0e79ee5` | `-p vertex-cli` | 7 | 6 caught, 1 survived |

What each list aims at:
- **Command:**
  - the limit as read (`+1` to `+0` or `+2`, no `take`);
  - each status number and each status choice;
  - the panic hook and `join`;
  - the worker stack;
  - the usage forms;
  - `create_new`, the mode, the attempts, `keep`, `Drop`, `sync_all`, the directory, the random name;
  - the report's escaping, stop and usage text;
  - the pipeline's phases.
- **Lexer:** `>` to `>=`, no check, a check after decoding, the wrong kind, 1:2, 16,000,000, the limit + 1.
- **Code generator:** division, stack argument and store each made one instruction longer.
- **Order and classification:**
  - a verification failure or a refusal of code generation as a rejection;
  - the output emptied, or its directory made, before the phases;
  - the source read before the command line is judged;
  - removal only when kept;
  - `check` through `build`.

Survivors:
- **Closed by a test and run again, caught each time:**
  - "the temporary file is made in the parent of the current directory": `output.rs`, the temporary file next to the output, at `f4d536d`.
  - "writing goes on after a failed write": `report.rs`, a writer that refuses, at `38e1185`.
  - "a code generation failure is a rejection": `pipeline.rs`, a frame of 268,435,454 cells, at `ea51331`.
- **Removed:** "the source text is kept while the output is written". `drop(text)` changed nothing observable, and the peak is in code generation, not in the write.
- **Argued, still open:**
  - "the temporary file is not kept after the rename": after the rename the temporary name no longer exists, so the `Drop` fails with NotFound. It differs only if another process creates that random name between the rename and the drop. `keep()` is there so that the drop never removes a name it no longer owns.
  - "the file is not flushed before the rename": tmpfs and ext4 report write errors at `write`, which the `ulimit -f 0` test catches. No test filesystem here defers them. See proposed decision 8.

**Mutations, second run: 115**, by a separate run on `6018ab4`, single-line mutations over `tools/cli/src/*.rs`, the lexer's size check and the two public escapes. 89 were caught and 26 survived.
- Its lists and outputs are in the session's scratch directory, `mut2-010-tools/`, not in the repository.
- Each survivor was run again from its list, unchanged, at `7d9aff1` with `orchestration/mutate.py --tests "-p vertex-cli"` in a detached scratch worktree. Two stack sizes were added, 256 and 512 KiB. Result: 19 caught, 9 survived, of 28.
- Where a test pins wording that is my own choice, it pins the present wording, not a requirement of the specification. The test says so.

Closed by a test, each caught at `7d9aff1`:

| Survivor | The test that now catches it |
| --- | --- |
| the panic hook names the line before the file | `internal.rs`, `assert_panic_line`: the line ends ` (<…>tests/internal.rs:<n>)` |
| a panic without a message says nothing | `internal.rs`: the line is exactly `… a panic without a message (…)` |
| the dot-slash advice is not escaped | `usage.rs`, `each_usage_error_says_what_is_wrong`: operand bytes `-\xff` give `` `-\x{ff}` `` both times |
| the build message is the check message | the same test: the exact problem line of each command |
| the usage lines are exchanged | `common::assert_usage_error`: exactly three lines, `usage: vertex build …` then `       vertex check …` |
| 63 attempts; 65 attempts | `output/tests.rs`: 64 names tried, and the error says "after 64 attempts" |
| any open error goes on to the next name | `output/tests.rs`: in a directory without write permission, `PermissionDenied` after one name |
| the digits are not padded | `output/tests.rs`: all 1,000 names have 16 lowercase hex digits |
| an unreadable source says output; an unwritable output says read | `assert_unreadable` and `assert_unwritable`: `vertex: <path>: cannot read the source: ` and `… cannot write the output: ` with the right path |
| the first verification problem is not the one named; the count is one short | `pipeline.rs`: two problems, the first one's position, "2 problem(s) in all" |
| no source position is said when there is none; a program place is said to have no position | `pipeline.rs`: `Place::Program` has no position text, a function that does not exist says "(no source position)" |
| no stack size for the worker | `depth.rs`: `RUST_MIN_STACK=65536`, so the default stack would overflow |
| a thread that cannot start is a usage error | `depth.rs`: `ulimit -p 1` makes the thread fail to start; status 3, one line. It returns early where the limit is not enforced, as for root |

Survivors that remain, argued as equivalent:
- **The worker thread has no name.** The name appears only in the runtime's own message for a thread that overflows its stack. Our hook does not print it, and `depth.rs` shows that no accepted program overflows.
- **The worker stack is 1 MiB or 3 MiB.** Both are enough for the deepest accepted program; what the test pins is said above. The 16 MiB is a margin.
- **The buffer is reserved for the whole limit** (`Vec::with_capacity(READ_AT_MOST)`). The same bytes are read with the same results. Only the address space differs, 16 MiB reserved and mostly untouched.
- **An empty parent is not replaced by `.`.** `Path::new("").join(name)` is `name`, the same file in the current directory as `./name`. The guard is there for clarity.
- **`sync_data` for `sync_all`.** Both flush the data and the size needed to read it, and both report the same deferred errors. `sync_all` also flushes timestamps, which nothing here needs.
- **The process id is not mixed into the hash.** The hash is keyed by random keys, so the pid adds nothing unpredictable, and it is in the name already.
- **The buffer is not flushed explicitly.** `BufWriter`'s drop flushes and ignores the error, which is what the explicit flush does.
- **The usage problem is not escaped a second time.** Every argument in a problem is escaped already by `quoted`, and the rest is fixed ASCII text. `escape_message` keeps backslashes, so on that text it changes nothing. The second escape is a guard for a future problem text.

**A race in the test harness, inherited from VTX-009, found by CI on this branch.**
- **What failed.** CI run 48373907746 on `6018ab4`, in `codegen::elf::end_to_end::traps::without_the_mask_the_same_write_is_killed_by_sigpipe`. It expected `(None, Some(13))` and got `(Some(70), None)`: the program's write to a pipe whose reader was closed did not raise SIGPIPE.
- **The cause.** The coordinator diagnosed it from the code, and I confirmed it by reading the code and reproducing it under stress.
  - `spawn` in `compiler/codegen/elf/end_to_end/mod.rs` made the pipe with `std::io::pipe()` and then dropped the reader.
  - Another test thread could fork in between. Its child holds a copy of every descriptor until its own `exec`, close-on-exec or not.
  - If the program under test wrote in that time, the pipe still had a reader, and the program exited 70.
  - The same window let the two tests that expect 70 with a broken pipe pass without testing anything.
- **The fix** (`78cbb4c`). A process-wide `RwLock`, `FORKS`:
  - It is taken shared around every start of a process in the compiler's tests: the harness's `spawn`, and the VTX-005 smoke test in `elf/mod.rs`, the only other process started in that test binary.
  - It is taken exclusively in `reader_gone`, which makes the pipe and drops the reader.
  - `Command::spawn` returns only after the child's `exec`, so while the lock is held exclusively no child of the process is between fork and exec, and none can be forked.
  - The `ETXTBSY` retry takes the lock for each attempt only, not while it sleeps.
  - A `Permit` may be held when the lock is taken, never the other way round, and nothing is taken under the lock, so there is no cycle.
  - The lock is not reentrant, so the pipe must be made before entering `forking`. The doc comments say so.
- **The stress test.**
  - One thread ran the control test's program with a reader-less pipe; three other threads meanwhile ran the same program through the harness with standard error captured.
  - The test was temporary and is not committed. It is kept in the scratch directory as `mut-010-lists/stress.rs`.
  - The run was under `orchestration/capped`, with the old harness in a detached worktree at `7d9aff1` and the new one at `78cbb4c`:

    | Harness | Runs | Killed by SIGPIPE | Exited 70 | Other | Runs started meanwhile by the other threads |
    | --- | --- | --- | --- | --- | --- |
    | old | 5,000 | 5,000 | 0 | 0 | 14,459 |
    | old | 100,000 | 99,983 | 17 | 0 | 293,368 |
    | new | 100,000 | 100,000 | 0 | 0 | 239,014 |

  - At the old rate of 17 in 100,000, the chance of none in 100,000 is about e^-17.
- **The same window in this task's own harness** (`62aa584`).
  - The tests of a reader that has gone, in `streams.rs` and `usage.rs`, took the reading end from the started child and closed it after `spawn`. The command could write while the pipe still had a reader, even without another thread.
  - Those tests now use `common::reader_gone()`, which makes the pipe without a reader before the start, under the same kind of lock.
  - Every start of a process in the command's tests goes through `common::forking`: `run_in`, `shell_in`, `execute`, the internal-error child, and the stdin, full-pipe and reader-gone tests.
  - There the expected status is the same either way, so the race could not fail a test; it could only make the test check nothing.

**The coordinator's own run of the list, at `c4aa31e`.** The 28 mutations above, from the same list, unchanged, with `orchestration/mutate.py --tests "-p vertex-cli"` in a detached scratch worktree: 19 caught, 9 survived, the same nine. `orchestration/checks.sh` at `c4aa31e`, run by the coordinator: all six pass, with the counts above. CI on `eabd780`: both jobs succeeded.

**A probe written from the specification**, by a prober agent that had not seen the change, on `6018ab4`. Between `6018ab4` and this revision only tests, the test harnesses and this file changed, so what it ran is the code under review.
- **Order.** It wrote its expected results from the specification before it read anything under `tools/cli/`, `compiler/` or this file. 32 command cases were added after the first full run, still before it read any of that code.
- **Cases: 1,134.** 797 sources, each run as `check` and as `build` (1,594 runs), and 337 cases of the command line, the file system, paths, the streams and sizes. Every run was under `orchestration/capped`.
  - 100 of the sources are seeded random programs whose exit status it computed with its own evaluator: 82 return, 17 divide by zero, 1 overflows.
  - All 14 kinds of diagnostic, with 6 to 133 sources each.
  - Sizes: 16,777,216 bytes accepted and one more rejected, a sparse file of 1 TiB, `/dev/zero`, and a FIFO that is fed without end.
- **Result: 1,134 of 1,134 agree, and it reports no finding.** On the first run 24 of 1,102 disagreed, none by a fault of the command:
  - 3 were its own expectations: a `let` without its `;`, a generator that let a shadowing `let` change a variable's type, and an output built under umask 0177 that it expected to run.
  - 21 were its harness: `timeout`, which `orchestration/capped` goes through, exits 125 when an argument is not UTF-8. Those paths are now made inside the shell, still under `capped`.
- **Besides the cases.** 300 mutants of valid programs: each gave status 0 or 1, the header form, the same standard error from `check` and `build`, and no panic text. The 1,892 runs of the small cases gave the same result on the debug binary. It also ran eight builds at once to one output path and a write failure made with `RLIMIT_FSIZE`, four runs outside the count, and reports no finding from them. Ten shapes of program at 5,000, 20,000 and 80,000 units grew linearly, 80,000 units in 0.1 to 0.37 s.
- **Not tried by the probe.** The densest program at the limit (6 to 9 GiB, over the cap); SIGKILL during a build, a full disk, a read-only file system; running as root; stack exhaustion.
- Its expectations, cases and results are in the session's scratch directory, `probe-010-tools/`, not in the repository. It named three gaps of the specification, listed with the gaps above.

**Measurements.** The release binary at `f4d536d`, under `orchestration/capped`, `/usr/bin/time` for wall time and peak RSS.

| Run | Wall time | Peak RSS | Result |
| --- | --- | --- | --- |
| `build`, `x=x/1…` line, 1 MiB | 0.36 s | 299,200 KiB | 46,552,453-byte executable |
| `build`, `x=x/1…` line, 4 MiB | 1.67 s | 1,373,960 KiB | 186,242,437-byte executable |
| `build`, `x=x/1…` line, 16,777,216 bytes | 6.93 s | 5,490,512 KiB (5.24 GiB) | 745,002,373-byte executable, 44.4 per source byte |
| `check`, the same 16,777,216 bytes | 3.07 s | 3,672,364 KiB | status 0 |
| `check`, `@` × 1 MiB | 0.29 s | 117,748 KiB | 1,048,576 lines |
| `check`, `@` × 4 MiB | 1.23 s | 464,712 KiB | 4,194,304 lines |
| `check`, `@` × 16 MiB | 5.29 s | 1,852,844 KiB | 16,777,216 lines, status 1 |

- The 16,777,216-byte build was the one heavy run allowed, with `VERTEX_MEMORY_KB=9000000`. ADR-0009 estimated "about 6 GiB".
- The source of that build is byte for byte the source of the ignored test `limit.rs::the_densest_line_builds_at_the_limit`.
- A valid source of exactly the limit, padded with a comment, takes 0.14 s for `check` in the debug build.
- `cargo test --workspace` takes 8.5 s wall.

## Skipped tests and why
- **`the_densest_line_builds_at_the_limit`** is ignored: it needs about 5.3 GiB and a release build. It has not been run as a test; its exact workload was run once through the binary, as above. To run it:

  ```
  VERTEX_MEMORY_KB=9000000 orchestration/capped cargo test --release -p vertex-cli --test limit -- --ignored --nocapture
  ```
- **Tests that need permissions** (chmod 000, read-only directories) return early when permissions are not enforced. Here they are enforced (uid 1000), so they ran.
- **`a_worker_thread_that_cannot_start_is_an_internal_error`** returns early if `ulimit -p 1` does not stop the thread, as for root. Here it is enforced.
- **Not tested:**
  - a signal killing `build` mid-write, which O2 allows to leave a temporary file;
  - running out of memory;
  - a filesystem that reports write errors late;
  - a source removed between `open` and the read. It is read through the open descriptor; a source removed before `open` is tested, as missing and as a dangling link.

## Correctness/security review notes
- **Untrusted text.** Every path, argument, OS error text and panic message on standard error is escaped by 6.2's rules, so each line is one line without terminal controls. This is tested with ESC, line feeds, U+202E, invalid UTF-8, and 400 random names.
- **The temporary file.**
  - `O_EXCL` never follows a planted link and never opens an existing file; both are tested.
  - The name is unpredictable.
  - The output may be a symlink. The rename replaces the link itself, and its target is untouched; this is tested.
- **Memory.** Input is bounded to 16 MiB + 1 byte before any allocation that depends on content. Memory is not bounded further; see the measurements.
- **The worker thread.** The panic hook is process-wide. The main thread does nothing but join and exit.

## Known limitations and outstanding questions
- The ten proposed decisions above.
- The survivors argued above: two of the first mutation run and nine of the second.
- The peak memory of a `build` at the limit is about 5.3 GiB, and of a `check` 3.5 GiB. Section 6.3 does not specify memory.
- `Cargo.lock` is outside the allowed paths; see "Files".
- `compiler/diagnostics` gained public functions, an addition to VTX-004's and VTX-020's module. The differential test of VTX-009 gained an assertion.

## Review findings and resolution
On pull request #39 in full, and in the board's record of this task. A Claude reviewer agent that did not write the change reviewed `176dbef`: a same-vendor agent review, not an independent one. It approved with suggestions that did not block.
- **F1, P3: the ten proposed decisions are recorded only in this file.** The procedure for a case the specification does not decide asks for an ADR that proposes the answer, and `docs/decisions/` is outside this task's paths. Accepted: VTX-021 is the task for that record, and VTX-011 depends on it, so no conformance fixture relies on a decision without one.
- **F2, a note: an existing output that is not a regular file is replaced.** The reviewer built to a FIFO and found a regular executable in its place. It is what O1 and O2 say. Accepted as a question for VTX-021.
- **Its rulings.** Each of the ten proposed decisions may merge as an implementation choice, and none of the ten changes what the language means. Of the five gaps: a standard error that cannot be written is decision 10; the command's other lines are all escaped, the conservative choice; the position of an invalid encoding is the lexer's existing behaviour (VTX-004), not changed here; the specification decides the umask case, and the command conforms; status 2 for `build` without `-o` on a rejected source is acceptable. The three lines of `Cargo.lock`, outside the task's paths, are "acceptable, not a blocking breach of scope". The argument for the fix of the race is right, from reading the code. Each of the eleven surviving mutations is argued rightly.
- **Not run at `176dbef`:** the ignored test `the_densest_line_builds_at_the_limit`. Its workload was run once by the implementer, through the release binary at `f4d536d` with the memory cap raised (the measurements above); neither the reviewer nor the prober ran it. Not run by anyone: the command as root, a file system that reports write errors late, a build killed while it writes.
- CI passed both jobs on `176dbef` (run 48404201881). The coordinator session merged it, squashed, as `c683e7d`, and then built the command from `main`: `examples/factorial.vtx` gives an executable that exits 120.

## Next ready tasks and blockers
- VTX-021 (the decision record for what the specification does not decide) is ready.
- VTX-011 (conformance, `tests/conformance/` and `examples/`) depends on this task and on VTX-021.

## Owner approval if applicable
None is required for the code. Whether any proposed decision should become specification text is a specification change: an RFC.

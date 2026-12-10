# Engineering handoff — VTX-024, ADR-0010: the four answers that change the command (second step)

Task ID: VTX-024
Primary: Claude (implementer agent)
Reviewer: not yet; a Claude reviewer agent, chosen by the coordinator. Any review is a same-vendor agent review, not an independent one.
Branch: `feat/VTX-024-command-changes`
Base SHA: `108f541` (`main`, the first step merged). Commits on the branch:
- `aa223d6`: the coordinator's claim;
- `f190957`: the tests, before the command changes (`test:`);
- `3226c31`: the implementation, with its unit tests (`feat:`);
- `b1b83ea`: the measured cost of the ignored 16 MiB case, in its comment (`test:`);
- `f91e724`: the record's interval paragraph and a Review entry (`docs:`);
- the commit that adds this handoff.

Head SHA: the commit that adds this handoff; the coordinator records it in `orchestration/tasks/board.json`.
Status: second step implemented, ready for the coordinator's checks, the mutation run, the prober and review. Nothing is pushed.

## Scope and acceptance criteria
The board's acceptance, second step: each accepted answer (C2, C6, C8 and C9, all accepted in pull request #50) implemented in `tools/cli/`, tests first, with the tests the record's Follow-up lists, each shown to fail without the change; the tests of VTX-010 that pin the old behaviour change with it; and the comment on `FORKS` in `tools/cli/tests/common/mod.rs` given VTX-022's reason.

Paths written: `tools/cli/` (source and tests), `docs/decisions/0010-command-behaviour.md` (the interval paragraph and a Review entry only), and this file. Nothing under `docs/specification/`, `compiler/`, the board or the README.

## Specification and ADR references
- `docs/specification/language-v0.1.md`, section 6.1 (the bullets of C1 to C4, C8 and C9, O1, O2, O7 and the line on looking and renaming), 6.2 (C5's paragraph, O5) and 6.3 (rows 0 and 2, C13).
- ADR-0010: C2, C6, C8 and C9, and C4, C5, C7, C13 and C16 where they meet them; "Follow-up", item 1; "Consequences and risks"; "Amendments".
- `docs/handoffs/VTX-024-adr-0010-accept-changes.md`: the 65 cases and the tests this step owes.
- `docs/handoffs/VTX-022-smoke-test-busy.md` and `compiler/codegen/elf/end_to_end/mod.rs`: the reason for `FORKS`.

## Implementation and files changed
### The command (`tools/cli/src/`)
- **`arguments.rs`** (C2): a third `Command`, `Help`, for exactly `["--help"]` or `["-h"]`. `--help` or `-h` with anything after it is a usage error whose line is ``vertex: `--help` takes nothing after it`` (it was ``unknown command `--help` ``). Everywhere else they are words like any other: `check --help` is still C3's line.
- **`report.rs`** (C2, C6):
  - `help()` writes the two usage lines (the same text as after a usage error) to standard output and flushes; a failed write or flush is returned. `help_unwritten` writes `vertex: cannot write the usage: <reason>` to standard error, escaped as C5 says.
  - `diagnostics` writes at most `MAX_HEADERS` (100) headers, then, only if more were found, one line `vertex: <n> more error(s) not shown`, the text passed through `escape_message`. Only the headers written are formatted. Both commands call it, so they write the same (O7).
- **`source.rs`** (C8): `read` returns a `Source`, the bytes and an `Identity` (device and inode) taken with `File::metadata` (`fstat`) on the open handle before it is read, never from the path. Through `/dev/stdin` that is the file standard input is open on; from a pipe, the pipe. If `fstat` fails, the source counts as unreadable: status 2 before the phases, for `check` and `build` alike, so O7 holds.
- **`output.rs`** (C8, C9): `write` takes the source's `Identity`. After `write_all` and `sync_all`, and directly before `rename`, `look` makes one `fs::metadata` (`stat`, links followed) of the output path:
  - the same device and inode as the source: refused, "it is the source file" (C8);
  - anything but a regular file: refused, "it is a directory / a FIFO / a socket / a device, not a regular file" (C9);
  - a regular file, or a link to one: renamed over, the link itself;
  - the `stat` fails (nothing there, a dangling link, a loop, `EACCES` or `ENOTDIR` on the way, or the output's own entry cannot be examined): the rename goes ahead and decides.

  A refusal returns an `io::Error` (kind `AlreadyExists`) before the rename, so the `Temporary` guard removes the temporary file, and the line is the usual `vertex: <path>: cannot write the output: <reason>`, status 2. Nothing else touches the output path (O2).
- **`lib.rs`**: `help()` for `Command::Help` (0, or 2 after reporting); `build` passes the identity to `output::write`. The crate documentation's order of work names C2, C6, C8, C9 and C16; the `Status` documentation names the new meanings of 0 and 2.

### Tests (`tools/cli/tests/`)
New files:
- `help.rs` (C2), 4 tests.
- `many.rs` (C6), 5 tests and 1 ignored.
- `same_file.rs` (C8), 7 tests.
- `not_regular.rs` (C9), 12 tests.

Changed files:
- `usage.rs`, `streams.rs` and `internal.rs` (below).
- `common/mod.rs`:
  - the `FORKS` comment;
  - `Run::of` made public;
  - `Scratch::fifo`, which runs `mkfifo` through `shell_in`, so through `forking`, because `std::os::unix::fs::mkfifo` is unstable in Rust 1.100.1 (checked: E0658);
  - `Scratch::socket` (`UnixListener::bind`, no process);
  - `Scratch::link`;
  - `Kept`, a snapshot of a directory's listing and of named entries (device, inode, link target, bytes), links not followed;
  - `listing`'s letters gain `s` for a socket and `c` for a device; both were `f`, and no existing test lists either.

Unit tests (`tools/cli/src/`), 10 new:
- `arguments.rs` 2;
- `report.rs` 3;
- `output/tests.rs` 4;
- `source.rs` 1.

### The record (`docs/decisions/0010-command-behaviour.md`)
- "Consequences and risks", the interval paragraph, C8's line now also says that `-o` naming a hard link or a symbolic link to the source exits 0 and replaces the link, where C8 requires status 2 with the link kept. The sentence stays true of the command before this change.
- "Review" gains "VTX-024: the four answers implemented": what each answer does in the command and which tests cover it.
- No quotation, no answer and no status line changed.

## Decisions (accepted vs proposed)
Accepted, and implemented here: C2, C6, C8, C9 (pull request #50); C16 and C5 (pull request #45), which say where the look falls and how the new lines are escaped.

Implementation choices a reviewer should question:
1. **One `stat`, links followed, for both C8 and C9**, as the record's "Cost of the check" describes; no `lstat`. `stat` and `lstat` differ only in the last component, so a `stat` that fails where the entry exists means a link that cannot be followed (replaced, C9) or an entry that cannot be examined at all (left to the rename).
2. **When the output's own entry cannot be examined, the rename decides.** The specification is silent (the first step's limitation 3). In every case found (`ENAMETOOLONG`, a directory of mode 000) making the temporary file or the rename fails as well, status 2.
3. **`fstat` failing on the open source makes it unreadable**, status 2 before the phases, for both commands. The alternatives are to skip C8 or to refuse after the phases; the first could lose the source, and the second would read the same failure differently in the two commands. It is not reachable in a test.
4. **C8 is tested before C9**, so a link to the source, or a FIFO that is both source and output, says "it is the source file". Either way the status is 2.
5. **Looking only once, just before the rename.** A refused build first writes and flushes the executable to the temporary file. An earlier look would also be "looking" under O2, but it would not replace the later one and is not needed.
6. **`--help` when the usage cannot be written writes one line to standard error** (`vertex: cannot write the usage: <reason>`). C5 allows lines there, and every other I/O error of the command reports itself; the tests pin it as present wording, not as a requirement.
7. **The usage of `--help` is the same two lines as after a usage error**, and the usage error's lines are unchanged apart from `--help x`/`-h x`. The brief asked that the usage error's wording take C4's wording with C2 "if the record gives one". The record gives none for the command's lines, which C5 makes not normative. Adding `vertex --help` to the usage would have changed 3-line assertions across VTX-010's tests.
8. **The closing line counts "errors"**, singular for one (`vertex: 1 more error not shown`). It carries no path, so its escaping has nothing to change; it is escaped anyway.

## Exact test commands and observed results
All run under `orchestration/capped`, as uid 1000, on Linux 7.0.0-43, x86-64, Rust 1.100.1, debug profile. Scratch directories are under `/tmp`, a tmpfs. The evidence files are in `/tmp/claude-1000/s/949422902579/scratchpad/try-024b/` (a scratch directory of the session, not in the repository).

### Written before the implementation
All the integration tests of `f190957`, with their expected statuses, lines, positions and wording, were typed from section 6.1, the record's answers and Follow-up, and the first step's "after" column, before any code under `tools/cli/src/` changed. That includes the present wording they pin: "`--help` takes nothing after it", "vertex: cannot write the usage: ", "vertex: <n> more error(s) not shown" and "it is the source file"-style lines, which the tests check only by the prefix `cannot write the output: `. The 10 unit tests were written in `3226c31` with the code, after it; their expected values were typed by hand (for example `vertex: 150 more errors not shown` for 250 diagnostics), but they were not run against the unchanged code, which lacks the functions they call.

### Failing before
`orchestration/capped cargo test --locked -p vertex-cli --no-fail-fast` at `f190957`, whose `tools/cli/src/` is `main`'s. Log: `before.log`, summary `before-summary.txt`. Six targets failed, 20 tests. Each failed on the old behaviour; a loop stops at its first case:

| Test | Answer | Failure on the unchanged command |
| --- | --- | --- |
| `help::help_and_h_alone_write_the_usage_to_standard_output_with_status_0` | C2 | `--help`: status 2, stdout empty, the usage error |
| `help::the_usage_goes_to_a_regular_file_that_is_standard_output` | C2 | `--help >usage.txt`: status 2 |
| `help::a_usage_that_cannot_be_written_to_a_pipe_whose_reader_has_gone_is_status_2` | C2 | 3 lines of usage error, not 1 |
| `help::a_usage_that_cannot_be_written_to_a_file_is_status_2` | C2 | the same |
| `usage::each_usage_error_says_what_is_wrong` (2 cases added) | C2 | ``unknown command `--help` `` for `--help x` |
| `many::a_hundred_and_one_errors_give_a_hundred_headers_and_one_line_more` | C6 | line 101 is a header, `many.vtx:101:1` |
| `many::errors_of_the_checking_phase_are_capped_the_same_way` | C6 | line 101 is a header, `names.vtx:102:16` |
| `many::check_and_build_write_the_same_lines_under_the_cap` | C6 | 200 lines, not 101 |
| `many::a_mebibyte_of_errors_gives_a_hundred_and_one_lines` | C6 | 1,048,576 lines, not 101 |
| `streams::a_full_pipe_holds_the_command_back_and_loses_nothing` | C6 | 200 lines, not 101 |
| `same_file::an_output_that_names_the_source_in_any_spelling_is_refused` | C8 | `-o same.vtx`: status 0 |
| `same_file::a_hard_link_to_the_source_is_refused` | C8 | status 0 |
| `same_file::a_symbolic_link_to_the_source_is_refused_though_c9_would_replace_it` | C8 | `sym.out`: status 0 |
| `same_file::an_output_that_a_source_link_leads_to_is_refused` | C8 | status 0 |
| `same_file::a_source_read_through_dev_stdin_from_the_output_is_refused` | C8 | status 0 |
| `not_regular::a_fifo_is_not_replaced` | C9 | status 0 |
| `not_regular::a_socket_is_not_replaced` | C9 | status 0 |
| `not_regular::a_link_to_a_fifo_a_socket_or_a_device_is_not_replaced` | C9 | `out -> f`: status 0 |
| `not_regular::a_link_to_a_directory_is_not_replaced` | C9 | status 0 |
| `not_regular::a_link_to_standard_output_that_is_a_pipe_is_not_replaced` | C9 | status 0 |

The cases after the first in each loop are in the first step's table, observed on the same unchanged code: `./`, `sub/../`, the absolute path, `-h`, the socket, `/dev/null` and the chain of links. Four are not in that table, and were observed on the unchanged binary for this handoff (`probe-old-extra.txt`): `.//same.vtx`, `far.out` (an absolute link to the source), `sub/up.out` (`../same.vtx`) and `chain.out -> sym.out -> same.vtx`. Each gave status 0 with the name replaced by an executable; `.//same.vtx` destroyed the source.

Passing on the unchanged command, and after: 12 new tests that pin what the answers leave alone. They are guards against refusing too much:
- `many::a_hundred_errors_or_fewer_are_all_written` (1, 99, 100);
- `usage::help_with_anything_else_or_spelt_otherwise_is_a_usage_error` (17 lines);
- `same_file::a_source_read_from_a_pipe_still_builds` and `a_rejected_source_is_status_1_whatever_the_output_names`;
- `not_regular`: the directory; a link to a regular file, empty or not; a dangling link; a loop and `ENOTDIR`; a link through a directory of mode 000; the link to standard output as a regular file (the residual C9 accepts in words); a rejected source with six kinds of output;
- `internal::a_failure_after_checking_comes_before_an_output_that_may_not_be_replaced` (C16, with the source and a directory as output).

### Passing after
At `3226c31`, the same command: every target passed (`after.log`). At `f91e724`, `orchestration/checks.sh > checks-f91e724.log 2>&1; echo "exit $?"` printed `exit 0` and:

```text
pass  format
pass  lint
pass  test
pass  documentation
pass  task board
pass  harness
revision f91e7242597df766081d38bd14270e83084b6fd1
```

There were 526 tests passed and 3 ignored (`limit` 1, `many` 1, the compiler's 1). `vertex-cli` went from 91 to 131: 26 to 36 unit tests, 65 to 95 integration tests. The compiler's 395 are unchanged. The run on the commit that adds this handoff is in the report to the coordinator.

### Existing assertions that changed, and why
- `usage.rs::a_command_that_does_not_exist_is_a_usage_error`: `&["--help"]` and `&["-h"]` removed from its list. By C2 they are no longer usage errors; the record's Follow-up names this test.
- `usage.rs::each_usage_error_says_what_is_wrong`: two cases added (`--help x`, `-h x`); none changed.
- `streams.rs::a_full_pipe_holds_the_command_back_and_loses_nothing`, as the Follow-up prescribes. The source is now 200 unknown names of 1,000 bytes, not 50,000 lines of `@`. It asserts 101 lines, not 50,000: the 100 headers at `names.vtx:<n+2>:16`, each with its whole name, then the closing line. Standard error must be more than 100,000 bytes, so that the pipe was overfilled. The "still running after 300 ms" assertion, the wait and status 1 are unchanged. Measured with the unchanged binary, 100 such headers are 105,194 bytes against a pipe of 64 KiB.
- `src/output/tests.rs`:
  - the three existing calls of `write` take the new third argument (an identity no output has);
  - `a_failed_rename_leaves_no_temporary_file` is unchanged and still passes, but its directory is now refused before the rename. A new test, `a_rename_that_fails_leaves_no_temporary_file`, keeps a failed rename covered (`out/` with nothing there, `ENOTDIR`).

Nothing else was weakened. `build.rs::an_output_path_that_is_a_link_is_replaced_and_its_target_is_left_alone` and `output.rs::an_output_path_that_is_a_directory_is_an_io_error` stay as they were and pass.

### The 65 cases of the first step, rerun
The case runner is `cases_after.py`, a copy of the first step's `try-024/cases.py`. Its `report` compares the observation with the "after" column, or with the outcomes allowed where there is a set. Two "after" strings were made comparable, and are listed in `diff`:
- `-h >stdout.txt` checks that the file holds both forms;
- the link to the source drops "(0 without)", since C8 is accepted.

It was run as `orchestration/capped /usr/bin/python3 -I cases_after.py ./vertex-3226c31 ./run-after` and printed `65 cases; as AFTER says: 65; disagreeing: 0` (`cases-after.out`). The 26 cases whose outcome changed are the same 26 the first step listed:
- C2: `--help`, `-h`, their two "no file created" cases and `-h >file`;
- C6: 101 and 200 `@`, 101 unknown names, 1 MiB of `@`;
- C8: eight cases;
- C9: FIFO, socket, links to a directory, a FIFO, a socket and `/dev/null`, the chain, the link to the source, and `/proc/self/fd/1` as a pipe.

The other 39 are as before, for example `--version`, `check --help`, a link to a regular file, a dangling link, a loop, `EACCES`, `ENOTDIR`, the rejected sources and `-o /dev/null` as uid 1000 (2, `Permission denied`). With standard output closed, `--help` and `-h` give 0, one of the outcomes C2 allows.

### Probes (not tests)
In `probes.txt`:
- `--help` and `-h` with standard output closed: 0, nothing on standard error;
- `build src.fifo -o out`, with a writer on the FIFO: 0;
- `build src.fifo -o src.fifo`: 2, `it is the source file`.

### Measurements (C6), `check` of `@` sources, debug build
`measure.sh` and `measure-pipe.sh`, with GNU `time -v` inside the cap. Standard error was counted through a pipe, path `at<N>m.vtx`.

| Source | Before (`main`): lines, bytes, time, peak | After: lines, bytes, time, peak |
| --- | --- | --- |
| 1 MiB | 1,048,576; 69,143,488 B; 1.03 s; 118,340 KiB | 101; 6,230 B; 0.15 s; 118,176 KiB |
| 4 MiB | 4,194,304; 279,907,264 B; 4.16 s; 465,300 KiB | 101; 6,230 B; 0.59 s; 465,080 KiB |
| 16 MiB | 16,777,216; 1,146,516,801 B; 17.06 s; 1,853,672 KiB | 101; 6,331 B; 2.39 s; 1,853,888 KiB |

Peak memory is unchanged and linear in the source: the phases still collect every diagnostic, as C6's option (b) says. Time falls about sevenfold. The ignored test `many::the_most_errors_a_source_can_have_give_a_hundred_and_one_lines` ran once, as its comment says: 2.39 s, passed.

C8 and C9 add one `fstat` per read and one `stat` per build. That cost was not measured.

## Skipped tests and why
- **Standard output closed at the start**: no test, as the Follow-up says (C2 allows 0 or 2). Probed: 0.
- **`--help >/dev/full`**: not used. The brief allows `/dev/null` as the only `/dev` path a test names as an output, and I read that strictly. `EFBIG` (`ulimit -f 0`, SIGXFSZ ignored) and `EPIPE` (a reader gone) stand in, through the same code path.
- **A device other than `/dev/null`, a block device**: making one needs `CAP_MKNOD`. A link to `/dev/null` is the device case. A direct `-o /dev/null` is not a C9 test here: as uid 1000 the temporary file cannot be made in `/dev`, and as root the unchanged command would replace the machine's `/dev/null`.
- **Anything as root**: nothing was run as root.
- **The race between the look and the rename**: the specification admits it and asks nothing. There is no deterministic test without a way to hold the command between the two calls.
- **The sticky-directory `EPERM`**: it needs a second user.
- **`fstat` failing on the source**: not reachable in a test.
- **No mutation run and no second computation** by me; they are the coordinator's to dispatch.

## Correctness/security review notes
- Nothing new can panic on input. `look` reads metadata only; the help path handles every write error; the cap uses `take` and `saturating_sub`. No `unwrap` or `expect` in `src/` outside tests, and no new recursion. Memory is unchanged; output is bounded at 100 headers plus one line.
- The output is never opened. A FIFO is only `stat`ed, so a build to a FIFO without a reader does not block. The tests would hang if it did.
- The look is not a security boundary, as section 6.1 says. Another process that can write the destination directory can change the entry between the `stat` and the `rename`.
- Identity is compared as `st_dev` and `st_ino`, from `fstat` of the source and `stat` of the output. On tmpfs, where these tests ran, the two agree. On overlayfs, NFS or FUSE their agreement was not checked.
- Every test makes its FIFOs, sockets, links and directories inside its own `Scratch` directory, which removes them (and restores the modes of locked directories). The only `/dev` path named is `/dev/null`, as a link target inside a scratch directory. The command replaces at most that link: the unchanged command did, the new one refuses.

## Known limitations and outstanding questions
1. **The output's own entry cannot be examined** (not through a link): section 6.1 does not say. Here the rename decides; in every case found it fails, status 2.
2. **`fstat` failing on the source**: section 6.1 does not say what "the file the source was read from" is then. Here the source is unreadable, status 2, for both commands (choice 3).
3. **The `/dev/stdout` residual**: a link to standard output, while that is a regular file, is replaced. C9 accepts this in words; `not_regular.rs` pins it.
4. **The window between look and rename** is open, as the specification says.
5. **SIGXFSZ** (VTX-025) is unchanged: a file-size limit at its default still kills the command and leaves a temporary file. That includes a `--help` whose standard output is a file under the limit; the tests ignore SIGXFSZ.

## Review findings and resolution
None yet. No reviewer, prober or mutation tester has seen this change.

## Next ready tasks and blockers
- **VTX-011** (conformance) depends on VTX-024. Its fixtures for C2, C8 and C9 can rely on this command once this merges. No fixture should assert an empty standard error for `--help`, a status with standard output closed, or anything of C6.
- **VTX-025** (the file-size limit) depends on VTX-024.
- With this merged, the interval paragraph of "Consequences and risks" describes the past. Rewording it is the coordinator's call.

## Owner approval if applicable
None needed for this step. The acceptance of C2, C8 and C9 was reported to the owner with pull request #50.

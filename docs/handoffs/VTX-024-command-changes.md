# Engineering handoff — VTX-024, ADR-0010: the four answers that change the command (second step)

Task ID: VTX-024
Primary: Claude (implementer agent)
Reviewer: a Claude specification guardian agent and a Claude reviewer agent, on pull request #53, at `a454fab`, `fa8fb9b` and `7e5b45e`. Both are same-vendor agent reviews, not independent ones.
Branch: `feat/VTX-024-command-changes`
Base SHA: `108f541` (`main`, the first step merged). Commits on the branch:
- `aa223d6`: the coordinator's claim;
- `f190957`: the tests, before the command changes (`test:`);
- `3226c31`: the implementation, with its unit tests (`feat:`);
- `b1b83ea`: the measured cost of the ignored 16 MiB case, in its comment (`test:`);
- `f91e724`: the record's interval paragraph and a Review entry (`docs:`);
- `1749dd8`: this handoff, first revision;
- `8ca6b35`: tests for the five gaps the mutation check found (`test:`, see "Review findings and resolution");
- `43985e9`: this handoff, second revision;
- `a454fab`: the coordinator's board entry;
- `d1cc4c7`: a test that a usage that cannot be written to a standard output open only for reading is status 2, failing (`test:`);
- `4d2a911`: the usage written through a duplicate of descriptor 1, which makes it pass (`fix:`);
- `19f2302`: C17 and C18 in the record, its Review entry corrected, and the third revision of this handoff (`docs:`);
- `268fbc5`: the read-only test also runs the reviewer's probe, `1<` from the shell on a file that holds a line (`test:`, F1);
- `2ffc1fe`: one `Scratch` for the unit tests, removed on drop and named at random (`test:`, F3);
- `a8da0ba`: the builds of `not_regular.rs` under a time limit (`test:`, F4);
- `80926eb`: the reviewer's findings in this handoff (`docs:`);
- `44050cd`, `ab28039`, `4a08678`, `fa8fb9b`: the coordinator's, C17 and C18 accepted and that acceptance reverted (net nothing), and board entries;
- `bb0ae76`: tests that an output whose own entry cannot be examined is refused by the look, failing (`test:`, C18 answer (a));
- `3f32bd8`: the second look and the refusal, with unit tests of the function that decides (`fix:`);
- `83073f0`: C18 rewritten in the record with answer (a), C17's wording, and this handoff brought up to date (`docs:`);
- `7e5b45e`: the coordinator's board entry, the head both agents reported on last.

Pull request #53 merged `7e5b45e` into `main` as `f9cb929`, a squash with the same tree, on 2026-12-09. After the merge, on the branch `chore/done-024` from `f9cb929`: one commit that puts C17 and C18 forward for acceptance in the record and adds this revision of the handoff (see "After the merge").

Head SHA: `7e5b45e`, the reviewed head of pull request #53, merged as `f9cb929`. The change on `chore/done-024` has a head of its own, which the coordinator records.
Status: second step merged, as `f9cb929`, at the reviewed head `7e5b45e`. The specification guardian and the reviewer agent reported on `a454fab`, `fa8fb9b` and `7e5b45e`; every finding has a disposition, and the reviewer's verdict on `7e5b45e` was "approved with nonblocking suggestions" (see "Review findings and resolution"). C17 and C18 merged as Proposed: the command follows C18 as proposed, and for C17's case it follows section 6.3, which C17 reads. The change on `chore/done-024` puts both forward for acceptance, with the guardian's sentence for C18, the reviewer's F6, the guardian's fix to C17's status line, and the guardian's report on `fa8fb9b` in "Decision evidence"; the implementer's commit, `1807d41`, accepts neither. In the next commits on that branch, pull request #54 (`49593b2`, then `3e414c4` after the reports on it), the coordinator set C17 and C18 to Accepted (second row; dated 2026-12-10, the day the reports on that pull request were finished and it merged), set the task to done on the board with its review record, added `vertex --help` under a file-size limit to VTX-025's entry, and corrected the comment on `refused` in `tools/cli/src/output.rs`, which called C18's refusal one of section 6.1's, and the three comments under `tools/cli/` that still called C18 proposed. That head merges only with the guardian's report and the reviewer agent's verdict on it.

## Scope and acceptance criteria
The board's acceptance, second step: each accepted answer (C2, C6, C8 and C9, all accepted in pull request #50) implemented in `tools/cli/`, tests first, with the tests the record's Follow-up lists, each shown to fail without the change; the tests of VTX-010 that pin the old behaviour change with it; and the comment on `FORKS` in `tools/cli/tests/common/mod.rs` given VTX-022's reason.

Paths written: `tools/cli/` (source and tests), `docs/decisions/0010-command-behaviour.md`, and this file. In the record: the interval paragraph, the sentence on the end of the interval, this step's Review entry, and C17 and C18 with their lines, at the coordinator's direction after the guardian's report. Nothing under `docs/specification/`, `compiler/`, the board or the README.

After the merge, the implementer's commit on `chore/done-024`, `1807d41`, writes only `docs/decisions/0010-command-behaviour.md` and this file: no code, no board, no specification. The coordinator's commits on that branch, pull request #54, write the status words of C17 and C18 in the record, the board and its README, four comments under `tools/cli/`, one that called C18's refusal one of section 6.1's and three that called C18 proposed, and sentences of this file; they change no code and no specification.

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
  - Since `4d2a911`, `help()` writes through a duplicate of descriptor 1, `io::stdout().as_fd().try_clone_to_owned()` made a `File`, not through `io::stdout()`. Rust's `Stdout` reports a write that fails with `EBADF` as written, so a standard output open only for reading gave status 0 for a usage nobody received. A duplicate that cannot be made is a usage that cannot be written, status 2. Standard error is still written through `io::stderr()`, whose `EBADF` is likewise lost; no status depends on it (C13), and the module documentation says so.
  - `diagnostics` writes at most `MAX_HEADERS` (100) headers, then, only if more were found, one line `vertex: <n> more error(s) not shown`, the text passed through `escape_message`. Only the headers written are formatted. Both commands call it, so they write the same (O7).
- **`source.rs`** (C8): `read` returns a `Source`, the bytes and an `Identity` (device and inode) taken with `File::metadata` (`fstat`) on the open handle before it is read, never from the path. Through `/dev/stdin` that is the file standard input is open on; from a pipe, the pipe. If `fstat` fails, the source counts as unreadable: status 2 before the phases, for `check` and `build` alike, so O7 holds.
- **`output.rs`** (C8, C9): `write` takes the source's `Identity`. After `write_all` and `sync_all`, and directly before `rename`, `look` makes one `fs::metadata` (`stat`, links followed) of the output path:
  - the same device and inode as the source: refused, "it is the source file" (C8);
  - anything but a regular file: refused, "it is a directory / a FIFO / a socket / a device, not a regular file" (C9);
  - a regular file, or a link to one: renamed over, the link itself;
  - the `stat` finds nothing (`ENOENT`: nothing there, or a link leads nowhere): the rename goes ahead, with no second look;
  - the `stat` fails otherwise: since `3f32bd8`, an `lstat` of the output path's own entry (C18, answer (a); proposed then, accepted in pull request #54). A link (a loop, `EACCES` or `ENOTDIR` on the way to its target) is replaced, as C9 says; nothing there goes on to the rename; an entry that is not a link is judged by the same rules as above; an entry that cannot be examined either is refused, "it cannot be examined: <error>". The decision is `decide`, a function of the two looks' results, so that unit tests can give it any error.

  A refusal returns an `io::Error` (kind `AlreadyExists`) before the rename, so the `Temporary` guard removes the temporary file, and the line is the usual `vertex: <path>: cannot write the output: <reason>`, status 2. Nothing else touches the output path (O2).
- **`lib.rs`**: `help()` for `Command::Help` (0, or 2 after reporting); `build` passes the identity to `output::write`. The crate documentation's order of work names C2, C6, C8, C9 and C16; the `Status` documentation names the new meanings of 0 and 2.

### Tests (`tools/cli/tests/`)
New files:
- `help.rs` (C2), 5 tests (4 at `f190957`; one more at `d1cc4c7`, standard output open only for reading, which shares the new helper `help_writing_to` with the reader-gone test, and since `268fbc5` also runs the shell's `1<`).
- `many.rs` (C6), 5 tests and 1 ignored.
- `same_file.rs` (C8), 8 tests (7 at `f190957`; one more at `8ca6b35`).
- `not_regular.rs` (C9), 12 tests.
- `unexaminable.rs` (C18), 2 tests, at `bb0ae76`: `file/`, the source as `ok.vtx/` and a 300-byte name are refused by the look, with everything kept and no temporary file; and a rejected source gives 1 with each.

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

Unit tests (`tools/cli/src/`), 10 new at `3226c31`, 3 more at `8ca6b35`, 2 at `bb0ae76` and 3 at `3f32bd8`:
- `arguments.rs` 2;
- `report.rs` 3, then 4 (a flush that fails), and the cap's table gains 102;
- `output/tests.rs` 4, then 5 (an output that is both the source and a FIFO), and the table of reasons gains a FIFO; then 7 (C18 refused by the look; a link through a directory that may not be searched still replaced), then 10 (`decide`: what the first look finds, a first look that finds nothing, and every branch after any other failure, each with six errors and no second look where none is due);
- `source.rs` 1, then 2 (what the identity takes).

The FIFO of the unit tests is the reading end of a pipe of the test process, named `/proc/self/fd/<n>` through a link in the scratch directory. The standard library cannot make a named FIFO, and the unit tests start no process.

### The record (`docs/decisions/0010-command-behaviour.md`)
- "Consequences and risks", the interval paragraph, C8's line now also says that `-o` naming a hard link or a symbolic link to the source exits 0 and replaces the link, where C8 requires status 2 with the link kept. The sentence stays true of the command before this change.
- "Review" gains "VTX-024: the four answers implemented": what each answer does in the command, which tests cover it, and what was run on the command before the change.
- After the interval paragraph, a sentence on when the interval ends: with the merge of pull request #53, for each departure the paragraph lists and C6's difference. It also says that `exec 0<&-; vertex check /dev/stdin`, still status 1, is not one of them and that VTX-026 tracks it.
- **C17** (the device and inode of the open source cannot be read) and **C18** (the output path's own entry cannot be examined), second row, each with `**Status:** Proposed.` on its status line and on its line in the header. Each also has a row in the table of questions and a paragraph in "Follow-up" and "Amendments", and is in the header's lists of second-row answers, evidence and "Supersedes". The command follows both as proposed.
- No existing quotation, answer or status line changed.

### After the merge: C17 and C18 put forward for acceptance (`chore/done-024`)
The coordinator's dispositions on `7e5b45e` deferred three wording changes to the change that puts C17 and C18 forward for acceptance. This change makes them in the record, with nothing else that binds:
- **C18's sentence**, the guardian's on `7e5b45e`, in its words, where the answer says that an entry that cannot be examined either is refused: "Its status 2 is section 6.3's, for a failure to write the output that the operating system reports, the sentence C17 reads for the source; C18 adds no ground of refusal to section 6.1." The answer also says that the command's line, `cannot write the output: it cannot be examined: <reason>`, says the same. C18's table row, status line, option (a), "Supersedes", "Follow-up" and "Amendments" now say what the sentence says where they called the case a refusal in a way that read as a ground of section 6.1, and "Decision authority" says that C18 is of the second row with it.
- **F6**, the reviewer's on `7e5b45e`: C18's "What a user would see change" now says that the reason changes in three of the four cases found and not in `locked/out`, where creating the temporary file fails first.
- **C17's status line**, the guardian's optional fix on `7e5b45e`: the command follows section 6.3 itself, which C17 reads, and not a proposed answer under the third row of the skill's table. The table's row for C17 and the note under the table say the same. C17's "Today" said that no failure of `fstat` had been produced; it now says none has been without fault injection, and gives the reviewer's injection on `fa8fb9b`.
- **Worded for acceptance**, as the record was for C2, C6, C8 and C9 before pull request #50 accepted them: C17 and C18 keep `Proposed.` on their header lines and status lines, and the header's line for them, the Date, "Reviewers" (three entries for pull request #53), "Decision authority", "Decision evidence" (the reports on `a454fab`, `fa8fb9b` and `7e5b45e`, and a line for the acceptance), the two rows of the table and the note under it, "Follow-up", "Amendments" and "Supersedes" read true before and after those four words change.
- **The interval**: one sentence in "Consequences and risks", that pull request #53 merged on 2026-12-09 as `f9cb929`, so the interval is over. What the paragraph says the departures were is unchanged.
- **Review** gains "Reports at `a454fab`, `fa8fb9b` and `7e5b45e`, pull request #53" and "VTX-024: C17 and C18 put forward for acceptance".

No quotation of specification text, no accepted answer and no status line but those of C17 and C18 changes.

**What the coordinator changes to accept.** For each answer accepted, `Proposed.` becomes `Accepted on <date> in pull request #<n>.` on its line in the header (`- C17: Proposed.`, `- C18: Proposed.`) and on its status line (`**Status:** Proposed. Second row: …` under C17 and under C18). Until the acceptance, `grep -n -E '^  - C1[78]: Proposed\.$|^\*\*Status:\*\* Proposed\.' docs/decisions/0010-command-behaviour.md` finds exactly those four lines. The number of the acceptance's pull request also goes in one place, the last line of "Decision evidence", in place of the placeholder `#NNN`; until then `grep -n '#N[N]N' docs/decisions/0010-command-behaviour.md` finds that one line. Nothing else changes. A copy of the record edited that way differed from it on exactly those five lines.

## Decisions (accepted vs proposed)
Accepted, and implemented here: C2, C6, C8, C9 (pull request #50); C16 and C5 (pull request #45), which say where the look falls and how the new lines are escaped.

**Proposed, and followed as proposed** (the third row of the table in `.claude/skills/vertex-rfc/SKILL.md`): C17 and C18, which this step puts forward in ADR-0010 at the guardian's request. Choices 2 and 3 below are those two answers. If either is refused, the command changes (the record's "Follow-up"). Pull request #53 merged with both Proposed. Since the change on `chore/done-024`, the record says more exactly what the command follows for C17: C17 records a reading of section 6.3, so for its case the command follows section 6.3 itself, and not a proposed answer under the third row (the guardian's optional fix on `7e5b45e`). C18 was followed as proposed until it was accepted. The coordinator set both to Accepted in pull request #54, on 2026-12-10, by the second row, with the guardian's verdict and the reviewer agent's approval on that pull request.

Implementation choices a reviewer should question:
1. **One `stat`, links followed, for both C8 and C9**, as the record's "Cost of the check" describes; an `lstat` only after that `stat` has failed for a reason other than `ENOENT` (C18). `stat` and `lstat` differ only in the last component, so a `stat` that fails where the entry exists means a link that cannot be followed (replaced, C9) or an entry that cannot be examined at all (refused, C18).
2. **When the output's own entry cannot be examined, it is refused** (C18, answer (a); proposed then, accepted in pull request #54). The specification is silent (the first step's limitation 3). Until `fa8fb9b` the rename decided, which gave status 2 in every case found (`ENAMETOOLONG`, `file/`, `ok.vtx/`; `c18-probe.txt`) but would have replaced the source or a non-regular file where the look fails and the rename succeeds. **No second look after `ENOENT`** is my reading of the coordinator's "nothing there → go on to the rename": both outcomes of a second look there (nothing, or a link that leads nowhere) are replaced, so it could change the outcome only if the entry changed between the two looks. Skipping it keeps a build to a new name at the calls it made before.
3. **`fstat` failing on the open source makes it unreadable**, status 2 before the phases, for both commands (C17; proposed then, accepted in pull request #54). The alternatives are to skip C8 or to refuse after the phases; the first could lose the source, and the second would read the same failure differently in the two commands. It is not reachable in a test.
4. **C8 is tested before C9**, so a link to the source, or a FIFO that is both source and output, says "it is the source file". Either way the status is 2.
5. **Looking only once, just before the rename.** A refused build first writes and flushes the executable to the temporary file. An earlier look would also be "looking" under O2, but it would not replace the later one and is not needed.
6. **`--help` when the usage cannot be written writes one line to standard error** (`vertex: cannot write the usage: <reason>`). C5 allows lines there, and every other I/O error of the command reports itself; the tests pin it as present wording, not as a requirement.
7. **The usage of `--help` is the same two lines as after a usage error**, and the usage error's lines are unchanged apart from `--help x`/`-h x`. The brief asked that the usage error's wording take C4's wording with C2 "if the record gives one". The record gives none for the command's lines, which C5 makes not normative. Adding `vertex --help` to the usage would have changed 3-line assertions across VTX-010's tests.
8. **The closing line counts "errors"**, singular for one (`vertex: 1 more error not shown`). It carries no path, so its escaping has nothing to change; it is escaped anyway.
9. **The usage goes through a duplicate of descriptor 1, and standard error does not.** The duplicate is the guardian's first fix, in safe std. Writing it through `File` is unbuffered: the 70 bytes go in one `write_all`, and nothing waits in `Stdout`'s buffer, since nothing else writes to standard output. Standard error keeps `io::stderr()`: its lost `EBADF` changes no status, which is what C13 requires. A duplicate costs one descriptor for the length of the write.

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

There were 526 tests passed and 3 ignored (`limit` 1, `many` 1, the compiler's 1). `vertex-cli` went from 91 to 131: 26 to 36 unit tests, 65 to 95 integration tests. The compiler's 395 are unchanged.

At `8ca6b35`, which adds the four tests of the mutation check (see "Review findings and resolution"), the same `cargo test` passed every target (`gaps.log`). `vertex-cli` has 135 tests passed and 2 ignored: 39 unit tests and 96 integration tests. The run of `orchestration/checks.sh` on the commit that adds this revision of the handoff is in the report to the coordinator.

The tests of `8ca6b35` were written after the implementation, from the mutator's list of survivors. Their expected values were typed by hand: the reasons are the ones `output.rs` gives, and `vertex: 2 more errors not shown` for 102 diagnostics. That each one fails without what it guards was shown by the mutation rerun, not by running it on older code.

### C2 with standard output open only for reading (the guardian of pull request #53)
**Written before the fix.** `help.rs::a_usage_that_cannot_be_written_to_a_standard_output_open_only_for_reading_is_status_2` was written and run before `report.rs` changed, and committed failing as `d1cc4c7`. Its expectations come from C2's bullet: status 2, nothing on standard output, and one line on standard error. For each of `--help` and `-h`, standard output is first a regular file of the scratch directory opened for reading, then the reading end of a pipe. Each is started through `forking`, like the reader-gone test. No `/dev` path is named.

**Failing before.** `orchestration/capped cargo test --locked -p vertex-cli --test help`, on `a454fab`'s command with the test added (`c2-read-only-before.log`):

```text
assertion `left == right` failed: --help, a file open for reading: Run { status: Some(0), signal: None, stdout: [], stderr: [] }
  left: (Some(0), None)
 right: (Some(2), None)
```

The loop stops at its first case. The other three were run on the same binary (`vertex-a454fab`) from a shell (`c2-read-only-before-probe.txt`): `--help` and `-h`, each with standard output a file open for reading and the reading end of a pipe, all gave status 0 with nothing on standard error and nothing written.

**Passing after**, at `4d2a911`: `cargo test -p vertex-cli` passes every target, 136 passed and 2 ignored (`c2-read-only-after.log`).

**Every other `--help` case, probed after the fix** (`c2-probe.sh`, output `c2-probe-after.txt`, binary `vertex-c2-fix`). For both `--help` and `-h`:

| Standard output | Status | Written |
| --- | --- | --- |
| a regular file | 0 | the usage once, 70 bytes, identical to the expected text |
| a pipe | 0 | the same |
| a file open for reading | 2 | nothing; `vertex: cannot write the usage: Bad file descriptor (os error 9)` |
| the reading end of a pipe | 2 | the same |
| closed at start | 0 | nothing, and nothing on standard error |
| `/dev/null` open for writing | 0 | nothing on standard error |
| `/dev/full` (a probe, not a test) | 2 | `No space left on device (os error 28)` |
| open for reading, with standard error closed or open for reading | 2 | nothing anywhere |

The pipe whose reader has gone and the file that may not grow are the existing tests, which pass. Standard output closed at start stays 0, which C2 allows. The reason is that the runtime has put `/dev/null` there, open for reading and writing. A scratch program built with this rustc showed it: descriptor 1, closed at start, is `/dev/null` with flags `0100002` (`O_RDWR`), and one opened for reading has `0100000` (`fd1-probe.txt`). With standard output open for reading, `check ok.vtx` gives 0, `check bad.vtx` 1, `build ok.vtx -o ok.out` 0 with the executable made, `build bad.vtx -o bad.out` 1 with nothing made, and a usage error 2. They are the same with standard error also open for reading, so no status depends on either stream (C13).

### Every integration test, on the command before the change
The integration tests as at `4d2a911` were laid over a detached scratch worktree of `108f541`, the command before this step; that worktree has since been removed. `tools/cli/src/` stayed `108f541`'s, and nothing else under `tools/cli/` differs. `orchestration/capped cargo test --locked -p vertex-cli --test '*' --no-fail-fast` gave 75 passed, 22 failed and 2 ignored (`old-108f541-tests.log`):
- The 22 that failed are the 20 of "Failing before" and two more. `same_file::a_pipe_that_is_both_source_and_output_is_refused_as_the_source` gave status 0 with nothing on standard error. `help::a_usage_that_cannot_be_written_to_a_standard_output_open_only_for_reading_is_status_2` gave the 3-line usage error of `--help`.
- The 75 that passed include every guard listed above.

### C18, answer (a): an output whose own entry cannot be examined (the guardian's report on `fa8fb9b`)
**Written before the change.** `unexaminable.rs` and two unit tests in `output/tests.rs` were written and run on the command of `fa8fb9b`, then committed failing as `bb0ae76`. Their expectations come from the coordinator's statement of answer (a): status 2, everything kept, no temporary file, and the refusal made by the look, not the rename. The unit test pins the reason, `it cannot be examined: <error>`, as present wording. The integration test checks only that the line says "cannot be examined" (C5).

**Failing before** (`c18-before.log`):

```text
output::tests::an_output_whose_own_entry_cannot_be_examined_is_refused_before_the_rename
  left: Some("Not a directory (os error 20)")
 right: Some("it cannot be examined: Not a directory (os error 20)")
an_output_whose_own_entry_cannot_be_examined_is_refused_by_the_look
file/: "vertex: file/: cannot write the output: Not a directory (os error 20)"
```

The guards passed there and pass after: a rejected source with each such output, and a link through a directory that may not be searched, which is replaced. The `not_regular.rs` cases for the loop, the link through a regular file and the link through a directory of mode 000 are unchanged and pass.

**Passing after**, at `3f32bd8`: `cargo test -p vertex-cli`, 143 passed and 2 ignored (`c18-after.log`). The unit tests of `decide` were written with it. They give it six errors as the first look's (`EACCES`, `ENOTDIR`, `ELOOP`, `ENAMETOOLONG`, `EIO`, `ENOMEM`), and for each, every second look: a link, nothing, a regular file, the source, a directory, and each of the six errors. A second look that must not be made panics. The first step's 65 cases on the new binary: 65 of 65 as expected (`cases-after-c18.out`).

**`strace`** (`strace-look.sh`, `strace-look-before.txt` on the binary of `fa8fb9b`, `strace-look-after.txt` on that of `3f32bd8`). The calls on the output path:

| `-o` | before | after |
| --- | --- | --- |
| `out`, nothing there | `statx` ENOENT; `rename` | the same |
| `out`, a regular file | `statx` = 0; `rename` | the same |
| `out -> out`, a loop | `statx` ELOOP; `rename` | `statx` ELOOP; `statx` with `AT_SYMLINK_NOFOLLOW` = 0, a link; `rename` |
| `file/` | `statx` ENOTDIR; `rename` ENOTDIR; status 2 | `statx` ENOTDIR; `statx` with `AT_SYMLINK_NOFOLLOW` ENOTDIR; no `rename`; status 2, "it cannot be examined" |

An ordinary build makes exactly the calls it made before. The output path is never opened.

**My mutation entries** (`mut-c18.json`), run in a detached scratch worktree of `3f32bd8`, since removed: `11 caught, 0 survived, 0 not applying or not compiling, of 11 run at 3f32bd8` (`mutate-c18-3f32bd8.out`). They are:
- the first look not following links;
- the second look following them;
- a second look after `ENOENT`;
- every failure but `ENOENT` let through (answer (b));
- a link found by the second look judged rather than replaced;
- an entry that is not a link let through unjudged;
- an entry that has gone refused;
- an entry that cannot be examined let through (answer (b));
- the reason without the error;
- `judge` letting the source through;
- `judge` letting what is not a regular file through.

**The interval sentence, checked by the code.** "Ends each departure listed above" holds without the guardian's exception clause, by the branches of `decide`:
- `-o` naming the source by any name, or a hard link to it: the `stat` succeeds and C8 refuses. If the `stat` fails other than with `ENOENT`, the entry is refused (it cannot be examined) or judged (refused as the source). `ENOENT` means nothing is there, so not the source.
- A FIFO, a socket, a directory, a device, or a link that leads to one: the `stat` succeeds and C9 refuses.
- A symbolic link is replaced only when following it fails. With `ENOENT` it leads nowhere. Otherwise its target cannot be examined at that moment, and C9's own sentence replaces it, the link and not what it names, unless C8 refuses it, which needs a look that can follow it.

Each listed departure has a test that fails on the command of `108f541` (`same_file.rs`, `not_regular.rs`, `help.rs`, `many.rs`), and `unexaminable.rs` covers the source behind an entry that cannot be examined. What remains is the window between the look and the rename that section 6.1 admits, which is not a departure. So the sentence is unchanged, and has no exception clause.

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

Rerun on the binary of `4d2a911` (`vertex-c2-fix`, `cases-after-fix.out`): `65 cases; as AFTER says: 65; disagreeing: 0`. Its output differs from `cases-after.out` only in one timing line.

### Probes (not tests)
In `probes.txt`:
- `--help` and `-h` with standard output closed: 0, nothing on standard error;
- `build src.fifo -o out`, with a writer on the FIFO: 0;
- `build src.fifo -o src.fifo`: 2, `it is the source file`.

For this revision, on the binary of `4d2a911`:
- `c18-probe.txt`: `build ok.vtx -o file/`, with `file` a regular file, and `build ok.vtx -o ok.vtx/` each give 2 with `Not a directory (os error 20)`, `file` and the source unchanged, and no temporary file left. The output's own entry cannot be examined, and the rename fails (C18).
- `stdin-closed-probe.txt`: `check /dev/stdin` with standard input closed at start gives 1, `missing-main`. This step does not change that case; VTX-026 tracks it.

### Measurements (C6), `check` of `@` sources, debug build
`measure.sh` and `measure-pipe.sh`, with GNU `time -v` inside the cap. Standard error was counted through a pipe, path `at<N>m.vtx`.

| Source | Before (`main`): lines, bytes, time, peak | After: lines, bytes, time, peak |
| --- | --- | --- |
| 1 MiB | 1,048,576; 69,143,488 B; 1.03 s; 118,340 KiB | 101; 6,230 B; 0.15 s; 118,176 KiB |
| 4 MiB | 4,194,304; 279,907,264 B; 4.16 s; 465,300 KiB | 101; 6,230 B; 0.59 s; 465,080 KiB |
| 16 MiB | 16,777,216; 1,146,516,801 B; 17.06 s; 1,853,672 KiB | 101; 6,331 B; 2.39 s; 1,853,888 KiB |

Peak memory is unchanged and linear in the source: the phases still collect every diagnostic, as C6's option (b) says. Time falls about sevenfold. The ignored test `many::the_most_errors_a_source_can_have_give_a_hundred_and_one_lines` ran once, as its comment says: 2.39 s, passed.

C8 and C9 add one `fstat` per read and one `stat` per build. That cost was not measured.

### After the merge (`chore/done-024`, from `f9cb929`)
Run in the worktree of `chore/done-024`, as uid 1000, everything built run through `orchestration/capped`. The files are in `/tmp/claude-1000/s/949422902579/scratchpad/try-done-024/`, a scratch directory of the session, not in the repository.
- **F6, on the command of `f9cb929`.** `orchestration/capped cargo build --locked -p vertex-cli` (exit 0), then `orchestration/capped /usr/bin/bash f6-cases.sh <binary> <scratch>` (`f6-cases.out`). The script runs the four cases of C18's "What the command did before this answer", each with `ok.vtx` and with a rejected source, and traces the calls on the output path with `strace`:

  | `-o` | Status | Reason | Calls on the output path |
  | --- | --- | --- | --- |
  | a 300-byte name | 2 | `it cannot be examined: File name too long (os error 36)` | the temporary file made; `statx`, then `statx` with `AT_SYMLINK_NOFOLLOW`, both `ENAMETOOLONG`; no `rename`; the temporary file removed |
  | `locked/out`, `locked` of mode 000 | 2 | `Permission denied (os error 13)` | the temporary file's `openat` fails with `EACCES`; no look and no `rename` |
  | `file/`, `file` a regular file | 2 | `it cannot be examined: Not a directory (os error 20)` | as the first, with `ENOTDIR` |
  | `ok.vtx/` | 2 | `it cannot be examined: Not a directory (os error 20)` | as the first, with `ENOTDIR` |

  In each, the scratch directory, the source and `file` were unchanged and no temporary file was left, and with a rejected source each gave 1. That `fa8fb9b` gave the rename's reason in the three others and `Permission denied` in `locked/out` is read from its `output.rs`, which also creates the temporary file before the look; its binary was not run.
- **The quotations.** `orchestration/capped /usr/bin/python3 -I apply.py <worktree> 7167ab9 64035ae f9cb929` and the same with `WORKTREE` (`apply-f9cb929.out`, `apply-worktree.out`; `apply.py` is the first step's, in `try-024/`). The two outputs are the same apart from the name of the head and one timing: 38 texts, old texts and anchors extracted, C2, C6, C8 and C9 applied to the specification at `64035ae` give the specification on `main` in all 24 orders, every subset in every order (65 runs) without a fault, and all 362,880 orders of the nine units with text applied to `7167ab9` give it too. `/usr/bin/python3 -I quotes.py <worktree> f9cb929 pr53-comments.txt` (`quotes.out`): the 19 blockquote lines of the record are those of `f9cb929`, in order; every quotation under a "Specification text" is in the specification on disk but C4's wording without C2, which C2's acceptance replaced; and every double-quoted string new in the record is in the record at `f9cb929`, in the specification or, for the guardian's sentence, verbatim in its report on pull request #53. The first step's `cases.py` was not run: no code changed.
- **Scope.** `git diff --stat` names only the record and this file, and `git diff f9cb929 -- docs/specification/` is empty.
- **The acceptance edit**, simulated on a copy of the record with `sed`: the four `Proposed.` and the placeholder, and nothing else, changed (5 lines).
- **`orchestration/checks.sh`**: its run on the commit that adds this revision is in the report to the coordinator.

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
- Every test makes its FIFOs, sockets, links and directories inside its own `Scratch` directory, which removes them (and restores the modes of locked directories). The unit tests' directories are removed the same way since `2ffc1fe`, and every build to a FIFO runs under a 10 s limit since `a8da0ba`. The only `/dev` path named as an output is `/dev/null`, as a link target inside a scratch directory. The command replaces at most that link: the unchanged command did, the new one refuses. The test of a standard output open for reading uses a file of its scratch directory and a pipe, so it names no `/dev` path.
- The usage's duplicate of descriptor 1 is closed when the write ends, and holds no descriptor past `help()`. Traced with `strace` on `vertex --help >out.txt` (`strace-help.txt`): `fcntl(1, F_DUPFD_CLOEXEC, 3) = 3`, one `write(3, …, 70) = 70`, `close(3)`. The usage is written once, in one call.
- Standard output open only for reading is no longer a silent success for `--help`. Standard error open only for reading still loses its lines silently, as a closed one does, and the status is the same (C13): checked for `check`, `build`, a usage error and `--help` (`c2-probe-after.txt`).

## Known limitations and outstanding questions
1. **The output's own entry cannot be examined** (not through a link): section 6.1 does not say. Here it is refused, status 2, after a second look (C18, answer (a)). ADR-0010 proposed this, and the command followed it as proposed; it was accepted in pull request #54. A link to the source whose target cannot be examined at the moment of the look is replaced (the link, not the source), as C9 says; the look cannot tell where it leads.
2. **`fstat` failing on the source**: section 6.1 does not say what "the file the source was read from" is then. Here the source is unreadable, status 2, for both commands (choice 3). ADR-0010 proposed this as C17, on the reading that section 6.3's "any other failure to read the source" already decides it; the command followed it as proposed. Since the change on `chore/done-024`, the record words this as the command following section 6.3, which C17 reads; C17 was accepted in pull request #54.
3. **The `/dev/stdout` residual**: a link to standard output, while that is a regular file, is replaced. C9 accepts this in words; `not_regular.rs` pins it.
4. **The window between look and rename** is open, as the specification says.
5. **SIGXFSZ** (VTX-025) is unchanged: a file-size limit at its default still kills the command and leaves a temporary file. That includes a `--help` whose standard output is a file under the limit; the tests ignore SIGXFSZ.
6. **A failed `sync_all`** of the temporary file fails the write (`output.rs`), but no test shows it. That needs a file system whose `fsync` fails, which takes fault injection, and this task does not build fault injection (the coordinator's direction). The mutation "a failed flush to disk does not fail the write" survives for this reason.
7. **The reason given for a block device** is not tested. A block device can be made only as root, and this task's tests may name no path under `/dev` as an output but `/dev/null`. The character device takes the same condition (`is_char_device() || is_block_device()`) and is tested through `/dev/null`.
8. **The pipe tests are Linux-specific.** They name a pipe as `/proc/self/fd/<n>`: the unit tests name one of the test process, and `same_file.rs` names the command's own standard input. The tests that read `/dev/stdin` depend on Linux in the same way, because there `/dev/stdin` is a link to `/proc/self/fd/0`. The unit tests of `decide` name errors by Linux's numbers, and the C18 tests expect Linux's messages for `ENOTDIR` and `ENAMETOOLONG`.

## Review findings and resolution
The mutator and the prober ran at `1749dd8`, and my rerun of the mutation list at `8ca6b35`. The mutator's list was run again at `3f32bd8`, after `4d2a911` (`report::help`) and `3f32bd8` (the second look), in the same scratch worktree as my C18 entries (`mutate-list-3f32bd8.out`). It printed `43 caught, 5 survived, 14 not applying or not compiling, of 62 run at 3f32bd8`. The five that survive are five of the six argued below; the sixth, the refusal's kind, no longer applies. The 14 that do not apply name code that has changed: the look, `refused`'s signature, `help()`, and the two device entries, as before. Six of them, ported to the present code (`mut-c18-ported.json`), gave 5 caught and 1 surviving, the refusal's kind again (`mutate-ported-3f32bd8.out`). The specification guardian and a reviewer agent reported on pull request #53 at `a454fab`, `fa8fb9b` and `7e5b45e`; the last table of this section gives every finding with its disposition. Both are same-vendor agent reports, not independent reviews.

### The specification guardian (pull request #53, at `a454fab`)
Its verdict: an ADR is needed, second row, for two cases the specification leaves open, and it has no objection once the named corrections are made. Each point, and what this revision did:
- **C2, standard output that cannot be written but is not closed** (its section 3). It is a departure, and the coordinator reproduced it: `vertex --help 1</dev/null` wrote nothing and exited 0. Fixed as the guardian's first option, tests first:
  - `d1cc4c7` adds the failing test;
  - `4d2a911` writes the usage through a duplicate of descriptor 1;
  - see "C2 with standard output open only for reading" above.
- **Two cases where the text is silent** (its section 4). They are recorded as C17 and C18, Proposed, second row, in ADR-0010, worded as the guardian gave them. The command follows both as proposed (choices 2 and 3).
- **The Review entry: `same_file.rs` has 8 tests, not 7.** Corrected, and every count in the entry recounted at this head: `help.rs` 5, `many.rs` 5 and 1 ignored, `same_file.rs` 8, `not_regular.rs` 12.
- **The Review entry: "Each test of a case these answers change failed on the command before the change".** That was not true of `same_file::a_pipe_that_is_both_source_and_output_is_refused_as_the_source`, which had not been run on that command. Every integration test of this change was then run on the command built from `108f541`, and the sentence now says what was run (see "Every integration test, on the command before the change").
- **The end of the interval.** The sentence is added after the interval paragraph. It says the interval ends with the merge of pull request #53, for each departure the paragraph lists. It also says that `exec 0<&-; vertex check /dev/stdin` is not one of them, still gives 1, and that VTX-026 tracks it.
- **No record needed** for checking C8 before C9 or for the wording of `--help x`: nothing to change.

### The reviewer agent (pull request #53, at `a454fab`): changes requested
- **F1 (P2, blocking)**: standard output open only for reading gives status 0. It is the guardian's point, fixed in `d1cc4c7` and `4d2a911`.
  - `268fbc5` makes the test cover at least what the reviewer's probe covers. The file holds `x\n` and is checked unchanged. Besides this test's own descriptor, the shell's `exec "$VERTEX" --help 1<read-only.txt` is run, as in the probe.
  - With `report.rs` put back to `a454fab`'s for a run, the test failed at its first case, status 0 against 2 (`f1-without-fix.log`). Then `report.rs` was restored. The shell's `1<` case comes after that one in the loop. It gave 0 on the old binary in the reviewer's probe and in `c2-read-only-before-probe.txt`.
  - At this head, the record's C2 line ("status 2 with a line on standard error when the write fails") and this handoff's "the help path handles every write error" are true. Every write error of the usage, `EBADF` included, and a duplicate that cannot be made are returned by `report::help` to `lib.rs`, which writes the line and gives status 2.
- **F2 (P3)**: the count in the record. Fixed in `19f2302`, with the guardian's two corrections.
- **F3 (P3)**: the unit test's directory had no guard. `2ffc1fe` adds `tools/cli/src/scratch.rs`, a test-only `Scratch` for the unit tests, used by `source.rs` and `output/tests.rs`.
  - Its directory is removed on drop, also after a failed assertion.
  - Its name is `vertex-cli-unit-<label>-<process>-<counter>-<16 hexadecimal digits>`, the digits a hash keyed at random by `RandomState`. So a leftover whose process number comes round again is not met.
  - `output/tests.rs` had a guard already, but its name was the process and a counter only, so the same collision could happen. It now uses the shared one. No other unit test makes a directory.
- **F4 (P3)**: the FIFO cases waited with no limit. `a8da0ba` starts every build of `not_regular.rs` through `forking` and waits with `wait_at_most`, 10 s, as `streams.rs` does, then collects the output. A command still running is killed, the test fails, and `Scratch` is dropped as the panic unwinds.
  - Shown with `look` made to open the output for writing first (`f4-look-opens.diff`). `a_fifo_is_not_replaced` and `a_link_to_a_fifo_a_socket_or_a_device_is_not_replaced` failed with "still running after 10s, killed". The other 10 passed, and the target finished in 10.03 s (`f4-look-opens.log`).
  - No `/tmp/vertex-cli-*` directory was left that was not there before the run.
  - `output.rs` was restored with `git checkout`, and the tree was clean.
- The reviewer's answers that need no change here: its mutation run (56 of 62 caught, and 13 of its own 15), its oracle at seed 7 (0 failures on the new binary, 1,029 of 3,600 on the base), and its reading of the temporary file left after SIGKILL, which agrees with what the prober's files show (above).

### The mutation check (the mutator, at `1749dd8`)
The mutator wrote 62 single-line defects against `tools/cli/src/` and ran them with `orchestration/mutate.py --tests "-p vertex-cli"`. It printed `49 caught, 13 survived, 0 not applying or not compiling, of 62 run at 1749dd8`. Five of the survivors were gaps in the tests. `8ca6b35` closes them with tests only; no code changed.

| Survivor | Test added in `8ca6b35` |
| --- | --- |
| `source.rs`: the device left out of the identity (`device: 0`), or taken from `rdev` | `source::tests::an_identity_is_the_device_that_holds_the_file_and_its_inode`: `Identity::of` takes `st_dev` and `st_ino` of a regular file, whose `st_dev` is not 0 and differs from its `st_rdev`. Two identities that differ only in the device, or only in the inode, are not equal. |
| `output.rs`: C9 checked before C8 | `output::tests::an_output_that_is_the_source_and_a_fifo_is_refused_as_the_source` (the reason is `it is the source file`). Also `same_file::a_pipe_that_is_both_source_and_output_is_refused_as_the_source`: `cat same.vtx \| vertex build /dev/stdin -o in.link`, with `in.link -> /proc/self/fd/0`. It gives status 2, one line, and a reason that speaks of the source, and leaves the link and the source as they were. It pins no more wording than that (C5). It was not run on the command before this step. |
| `output.rs`: a FIFO gets the generic reason | A FIFO, `to-fifo`, in the table of `what_is_not_a_regular_file_is_not_replaced_directly_or_through_a_link`. |
| `report.rs`: the singular for a count of 2 | 102 diagnostics in the cap's table: `vertex: 2 more errors not shown`. |
| `report.rs`: the usage not flushed | `report::tests::a_usage_whose_flush_fails_is_an_error`. The mutator judged this one unobservable through the command, since Rust's standard output is a line writer and the usage ends in a line feed. I did not check that. Either way, `help_to` takes any writer, and a writer that fails only when flushed must give an error. |

**C16's order.** No mutation was written for it. The guard `internal::a_failure_after_checking_comes_before_an_output_that_may_not_be_replaced` was run with the look moved before code generation. The change, in `wt-024b` and not committed: `output::look` made `pub(crate)`, and in `build` the look called before `(pipeline.build)`, with status 2 when it refuses. The diff is `c16-look-first.diff`. The guard failed: `a.vtx: vertex: a.vtx: cannot write the output: it is the source file`, `left: Some(2)`, `right: Some(3)` (`c16-look-first.log`). The other 7 tests of `internal.rs` passed. The two files were restored with `git checkout`, and the tree was clean at `8ca6b35` afterwards.

**The rerun.** The same list was run at `8ca6b35` in a detached scratch worktree (since removed) with `python3 -I orchestration/mutate.py --list …/list.json --tests "-p vertex-cli"`. It printed `54 caught, 6 survived, 2 not applying or not compiling, of 62 run at 8ca6b35` (`mutate-8ca6b35.out`). The two that did not apply are the two device mutations. Their `old`, `device: metadata.dev(),`, now also occurs in the new unit test, so it is not unique in `source.rs` any more. Run again with `old` widened to `Self {` and that line (`list-unique-device.json`), both were caught (`mutate-8ca6b35-device.out`). So 56 of 62 are caught.

One caught mutation is equivalent in behaviour. "The device and inode are exchanged" swaps the two fields on both sides of every comparison, so equality is the same relation. The new unit test catches it because it pins which field holds which. A reviewer may call that over-specification. I kept it because the fields are named.

The six that survive, and why no test can tell them from the code:

| Survivor | Argument |
| --- | --- |
| `source.rs`: the identity from `fs::metadata(path)`, not from the open file | `stat` of the path follows the links the `open` followed, so it describes the same file. They differ only if what the path names changes between the open and the `stat`, the race the module documents. For `/dev/stdin`, both reach the same pipe or file through `/proc/self/fd/0`. Unchecked: a file system that gives an open file another device or inode than its name. |
| `output.rs`: `temporary.keep()` removed after the rename | After a rename that succeeded, the temporary name does not exist. The `Drop` guard's `remove_file` fails, and its error is ignored (`let _`). What differs is one failed `unlink`. A file somebody creates under that random hidden name between the rename and the end of `write` would be removed: a race against a name chosen for this run. |
| `output.rs`: a failed `sync_all` ignored | Needs fault injection; known limitation 6. |
| `output.rs`: a block device gets the generic reason | Needs root or a `/dev` output; known limitation 7. |
| `output.rs`: a refusal of kind `NotFound`, not `AlreadyExists` | Nothing reads the kind of a refusal. `lib.rs` gives status 2 for every error of `output::write`, and the line written is the error's message, which for `io::Error::new(kind, message)` is the message alone. The only kind read in `output.rs` is that of creating a temporary file, a loop a refusal never reaches. So the kind is not meant, and no test pins it. `ErrorKind::Other` would say so more plainly; that is a change of code, and I did not make it. |
| `report.rs`: the left-out line not escaped | The text is `format!("{count} more {noun} not shown")`: the decimal digits of a `usize`, spaces, and fixed ASCII words. `escape_message` changes only control characters and U+061C, U+200B to U+200F, U+2028 to U+202E, U+2060 to U+2064, U+2066 to U+206F and U+FEFF (`compiler/diagnostics/mod.rs`). None can occur in that text, so it is returned unchanged for every count. The escaping stays (decision 8). |

### The probe (the prober)
The prober's reference was written from the specification. It ran 28,727 generated cases with seed 101 in 14 families: `argv` 4,000; `diag` 4,000; `outs` 8,000; `same` 3,000; `stdio` 3,000; `names` 2,000; `stdin` 1,000; `src` 1,000; `long` 600; `umask` 600; `fsize` 800; `mem` 300; `kill` 400; `big` 27. It reported 0 failures and nothing undecided (`probe-024b-tools/final-101.txt`, a scratch directory of the session).

**What the `kill` family's files show** (`res-kill-101.txt`, and the same block in `final-101.txt`), read against `oracle.py`:
- In 400 builds of 20,000 to 60,000 lines, each was sent SIGKILL after a random 0.02 to 0.3 s, unless it had ended first.
- 101 ended with status 0 before the time ran out. For the other 299 the time ran out and SIGKILL was sent: 296 ended with status -9, and 3 had already exited with status 0 (`build/0(killed)`).
- Under `cats` there is `"note:temporary file left after status -9": 1`. `judge_atomic` adds that note once for each `.vertex-<pid>-<hex>.tmp` that was not there before, so exactly one of the 296 killed builds left a temporary file.
- `failures` is 0: every output path named what it named before or the complete executable.

The prober's report to the coordinator, that no leftover temporary file was seen in 400 killed builds, does not match its own files, which show one in 296. One temporary file left by SIGKILL is what section 6.1 allows: "if a signal ends the process, a temporary file may remain (O2)". Nothing can remove it, since no code runs after SIGKILL. The coordinator reports that the prober's oracle fails on the command before this step; I did not check that. The prober's files do not name the revision it ran; `tools/cli/src/` is the same at `3226c31`, `1749dd8` and `8ca6b35` but for tests.

### The specification guardian (pull request #53, at `fa8fb9b`)
Its verdict: an ADR is needed for C17 and C18, second row, and they are recorded here as Proposed. It has no objection to merging once a clause is added to the interval sentence. It did not yet find that C18 may be accepted as written. Each point, and what this revision did:
- **C2 after the fix**: no objection. `--help >file` under a file-size limit is killed by SIGXFSZ, which is new with C2 and belongs to VTX-025. It is checked and noted under "Next ready tasks", and in the record's open question on file size.
- **C17 and C18's wording**: the header and the paragraph after "Question" now say "C17 records a reading of section 6.3 for a case its words do not name; C18 fills a gap", and the header says both were met implementing C8 and C9.
- **C18 weighed unfairly**: (b) gave up C8's and C9's guard exactly when it cannot be checked, to save one system call. The coordinator took answer (a). The command (`3f32bd8`), its tests (`bb0ae76`) and the record's C18 now follow it. The record gives (a) as the answer and (b) as the option declined, each with its cost, and says that the guardian of pull request #50 offered (a)'s substance and that only its wording was declined.
- **The interval sentence's clause** ("except where the output path's own entry cannot be examined and the rename over it succeeds"): with (a) that case is refused, so the clause is not needed. How that was checked is under "C18, answer (a)" above.

### The reviewer agent (pull request #53, at `fa8fb9b`): approved with nonblocking suggestions
The coordinator did not use this approval to merge: the guardian's report on the same commit changed C18's answer and the code, so the head moved and went back to both agents.
- **F1 to F4**: resolved, each checked again. Among the checks: every state of standard output for `--help` and `-h`, `strace` of the duplicate of descriptor 1, and an `EMFILE` injected into that duplicate, which gives status 2.
- **F5 (P3)**: the header and the paragraph after "Question" said the specification decides neither C17 nor C18, against C17's row, its option (a) and "Amendments". The same point as the guardian's on wording; reworded in `83073f0`.
- **N2**, a mutation that takes a failed duplicate for a usage written, survives: no test can reach it without fault injection, and the injected `EMFILE` shows the code right. It joins the survivors argued above.
- Also: C17 matches the code under an injected failure of `fstat` (`EIO`); C18's four cases match the code; 74 of 83 mutations caught, the survivors the six above, its own R3 and R15, and N2.

### The specification guardian (pull request #53, at `7e5b45e`): no objection to merging
An ADR is needed, second row, with C17 and C18 Proposed and the command following them. For acceptance, C17 leaves the meaning of the language alone as written, and C18 does once one sentence is added.
- **The sentence for C18**: without it, C18's "refused" reads as a new ground of refusal in section 6.1, which would be specification text, of the first row. The coordinator took it as a condition of acceptance, not of the merge, and deferred it to the change that puts C17 and C18 forward. Made there (see "After the merge").
- **C17's status line** (optional): it cited the third row of the skill's table, for undecided cases, while C17 is a reading of section 6.3. Deferred and made the same way.
- The interval sentence is true without the clause, and the sentence on `--help` under a file-size limit is in the right place. Nothing else to change.

### The reviewer agent (pull request #53, at `7e5b45e`): approved with nonblocking suggestions
- **F6 (P4)**: C18's "What a user would see change" was untrue of `locked/out`, whose reason does not change, since creating the temporary file fails before any look. Deferred by the coordinator to the change that puts C17 and C18 forward, and made there, checked on the command of `f9cb929` (see "After the merge").
- It would approve C17 and C18 for acceptance as worded once F6 is fixed, and asked that the acceptance add the guardian's report on `fa8fb9b` to "Decision evidence". Made the same way.
- Also: 28 outputs, each with an accepted and a rejected source, on the binaries of `7e5b45e` and `fa8fb9b`, the same status in every case; every branch of C18 by an `EIO` injected into `statx`; C16's order with three outputs that C18 refuses; 89 of 98 mutations caught, the 9 survivors all argued before (the six above, R3, R15 and N2).
- Not checked by it: anything as root; FUSE, NFS or overlayfs; the transient and two-failure branches other than by fault injection.

### The merge
The coordinator merged `7e5b45e` as `f9cb929` on 2026-12-09, with C17 and C18 Proposed, on the reviewer's verdict on that exact commit, CI passing on it and no blocking finding open. F6 was deferred with a disposition.

### Every finding on pull request #53, and its disposition

| Finding | From, at | Disposition |
| --- | --- | --- |
| C2: a standard output open only for reading gives 0 (guardian point 3; reviewer F1, P2, blocking) | both, `a454fab` | fixed, tests first: `d1cc4c7` failing, `4d2a911`; `268fbc5` adds the reviewer's probe. Confirmed by both at `fa8fb9b` |
| Two cases the specification leaves open (guardian point 4) | guardian, `a454fab` | recorded as C17 and C18, Proposed, second row (`19f2302`) |
| The Review entry: the count of `same_file.rs`, and which tests were run before the change (guardian point 1; reviewer F2, P3) | both, `a454fab` | corrected in `19f2302`, after every integration test was run on the command of `108f541` |
| The interval ends with the merge of pull request #53 (guardian point 1) | guardian, `a454fab` | added in `19f2302` |
| F3 (P3): a unit test's directory without a guard | reviewer, `a454fab` | `2ffc1fe` |
| F4 (P3): the FIFO cases without a time limit | reviewer, `a454fab` | `a8da0ba` |
| `--help >file` under a file-size limit is killed by SIGXFSZ | guardian, `fa8fb9b` | in the record's open question (`83073f0`); VTX-025's board entry is the coordinator's |
| The wording of C17 and C18 (guardian; reviewer F5, P3) | both, `fa8fb9b` | reworded in `83073f0`; confirmed by both at `7e5b45e` |
| C18 weighed unfairly: answer (b) gave up C8's and C9's guard | guardian, `fa8fb9b` | the coordinator took (a): `bb0ae76` failing, `3f32bd8`, `83073f0` |
| A clause for the interval sentence | guardian, `fa8fb9b` | not needed with (a); the guardian agreed at `7e5b45e` |
| N2, a mutation that survives | reviewer, `fa8fb9b` | argued: untestable without fault injection; the injected `EMFILE` shows the code right |
| The sentence for C18 | guardian, `7e5b45e` | a condition of acceptance; made in the change on `chore/done-024` |
| C17's status line (optional) | guardian, `7e5b45e` | made in the change on `chore/done-024` |
| F6 (P4): `locked/out` in C18's "What a user would see change" | reviewer, `7e5b45e` | made in the change on `chore/done-024`, checked on the command of `f9cb929` |
| The guardian's report on `fa8fb9b` in "Decision evidence" | reviewer, `7e5b45e` | made in the change on `chore/done-024` |

## Next ready tasks and blockers
- **VTX-011** (conformance) depends on VTX-024. Its fixtures for C2, C8 and C9 can rely on this command once this merges. No fixture should assert an empty standard error for `--help`, a status with standard output closed, or anything of C6.
- **VTX-025** (the file-size limit) depends on VTX-024.
- With this merged, the interval paragraph of "Consequences and risks" describes the past. Since the change on `chore/done-024`, it ends by saying that pull request #53 merged on 2026-12-09 as `f9cb929`, so the interval is over; what it says the departures were is unchanged.
- **C17 and C18** merged Proposed and are put forward for acceptance, by the second row, by the change on `chore/done-024`. To accept, the coordinator changes the four words and the one number that "After the merge" names; the coordinator did so in pull request #54, and both were accepted there. Had either been refused, the record's "Follow-up" says what would have changed in the command.
- **VTX-026** (a standard stream closed when the compiler starts) is unchanged by this step: `check /dev/stdin` with standard input closed still gives 1.
- **VTX-025** (the file-size limit): the guardian of pull request #53 found that `vertex --help >file` under a file-size limit is killed by SIGXFSZ at its default, which is new with C2, since the usage now goes to standard output. Checked here under dash (`xfsz-help-probe.txt`): `ulimit -f 0; exec vertex --help >usage.txt` ends with 153 and an empty file; with SIGXFSZ ignored, 2. The record's open question now says so; the board entry is the coordinator's.

## Owner approval if applicable
None needed for this step. The acceptance of C2, C8 and C9 was reported to the owner with pull request #50. C17 and C18 are of the second row, which needs no report to the owner.

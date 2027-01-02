# RFC-0006 — The start of the command where `fcntl` is refused or `poll` fails: ADR-0012's W4 amended
Status: Accepted, by the first row of `.claude/skills/vertex-rfc/SKILL.md`, in the pull request that adds this record: in force when that pull request merges, and not before. That needs both vendors' approval of its exact final head. Nothing of it is in the code until a second pull request, VTX-049's implementing step, merges.
Task: VTX-049, its first step
Author: Claude (Claude Code; session vertex-architecture)
Reviewer: which reports and approvals the final head has is on that pull request, not here
Decision authority: delegated agents, both vendors (`GOVERNANCE.md`, "Delegated engineering authority"). A specification guardian's report of exactly what changes for a user comes first. The owner is told and may overrule it. **Whether v0.1 waits for this change, or takes it, is the owner's** (ADR-0012, W3; VTX-011's questions 2 to 4), and this record does not answer it.
Form: an RFC, which `AGENTS.md` asks for where a security boundary changes: this record amends ADR-0012's W4, and so the exception for `unsafe` in ADR-0011's X3. W4 says of its text that "A byte that differs is an amendment of W4, by the first row" (ADR-0012, line 910). It was first written as ADR-0019, a number that nothing merged names.
Supersedes: none. It amends ADR-0012's W4: its steps 1, 4, 5 and 6, rows B, E, E′, G and G′ of its decision table, "Its property", its cost, "What is not fixed", its withdrawn question to the owner, its limitation for a user, its safety argument and its pinned text. In W2 it amends "What the fix leaves" and what the text says part by part. "What the records then read" has each. The entry of ADR-0017 is not changed by a byte.
Date: 2026-12-31; accepted 2027-01-01, in pull request #149; corrected after that, on the same day and on the next, in pull request #150, VTX-049's implementing step. Each correction is marked "corrected on 2027-01-01" or "corrected on 2027-01-02" where it stands, and either mark always means after the acceptance. The owner's answers, under "Owner decision", were added then too. The decision and the pinned text are as accepted.

**Citations.** Lines of the records, the code and the tests are those of `main` at `6e41ce0`. **"The start"** is the command's code that runs from `.init_array` before the Rust runtime's (W4), and **"the runtime"** the Rust runtime's own start after it. A **state** names descriptors 0, 1 and 2 in turn: `u` usable, `c` closed, `p` open only as a path. 134, 137 and 159 are what a shell reports for an end by SIGABRT, SIGKILL and SIGSYS. "Today" is the command at `6e41ce0`, whose sources of the command are those of the release candidate `0aa4c69`.

## Problem and motivation
### The question
What does the start do where `/dev/null` cannot be put on a closed descriptor and a policy refuses `fcntl`, or `poll` fails, as it does at a limit of fewer than three open files? Today it returns, and the runtime ends the process by SIGABRT.

### Context
- **W4 left these ends on purpose, and said so** ("Its cost", lines 503 to 506; "What is not fixed", line 948): row E, `fcntl` refused with an error; row B, `poll` failing with `EINVAL`, `ENOMEM` or `EAGAIN`, a limit of 1 or 2 open files included. ADR-0016 and VTX-011 added the limit of 0. They are issues #69 and #79, and the owner does not release v0.1 with the defect of #69 (W3).
- **W4 named what a fix would need**: "a way to tell a closed descriptor from one open only as a path that changes no run of today's" (line 990). It is not needed. Where `poll` has reported a descriptor, W4 puts the placeholder on it in both cases. Where `poll` has failed, the runtime itself says which descriptors it will fill, by `fcntl(F_GETFD)`, and the start can ask the same. Only where `fcntl` is refused for one of the three does nothing tell, and there the start leaves them alone (row B3′).
- **Issue #96**: the start's one line goes out in eight `write` calls.
- **`EINTR`.** After it the runtime asks `poll` again. W4 does not say so, and lists `EINTR` among what was not run (lines 496 and 957). Today's start returns on it, so where `/dev/null` cannot be opened the runtime then aborts.

### Requirements
1. **No start that works today ends otherwise.** It stands above the others. How far it holds depends on the kind of fault:
   - **A call is refused, or the process killed for it, for good.** This meets the start's call and the runtime's alike. A refusal is a true answer: the call did nothing, and says so. Here the requirement holds without exception, by the design ("Why no lasting refusal changes a start that works", under "Rationale"), and it held in every start that was run.
   - **A call answers falsely**: `fcntl` calls an open descriptor closed or a closed one open, `dup` reports a duplicate that it did not make, `poll` reports a usable descriptor as unusable, or leaves out one that is closed and reports a higher one (corrected on 2027-01-01: the last was not named here). Here this record gives no promise. "What gets worse", 2 and 8, has the numbers.
   - **A fault meets one of two equal calls and spares the other**, because it counts them or lasts only for a moment. Here it does not hold. "What gets worse", 1, 4 to 7 and 9, has the cases.
   - **Therefore the start asks `fcntl` nothing in an ordinary start**: nothing where `poll` reports none of the three, and nothing where `/dev/null` opens. A policy that kills a process for `fcntl` lets both work today, and would end them with 159 if the start asked. The test `where_poll_reports_nothing_or_dev_null_opens_the_start_asks_fcntl_nothing`, which comes with the change, holds this by the calls that the start makes.
2. Where a descriptor is closed, or was reported by `poll`, and neither `/dev/null` nor the placeholder can be put on it, the end is section 6.3's status 2 with its one line (W2's second paragraph), and not a signal. This does not hold for the starts under "What stays", whose end can be 134, as today: row B3′, where the start puts nothing on any descriptor, and a refused `close` at a limit on open files are among them.
3. No new `unsafe`, no new foreign function, and no kind of system call that the command does not make already.
4. Every sentence that this makes false is listed, with what it then reads.

## Proposed semantics and examples
**Option (d), below under "Alternatives".** W4's answer stays: B2R, a start in `vertex-xfsz` that asks `poll` first. Its steps read:

> 1. asks `poll` about descriptors 0, 1 and 2 as the runtime asks next: the three, no events, timeout 0, and again as long as it fails with `EINTR`. If `poll` fails with `EINVAL`, `ENOMEM` or `EAGAIN`, it goes on with step 7. If it fails with any other error, it returns;
> 2. returns if `poll` reports none of the three `POLLNVAL`;
> 3. otherwise makes the runtime's opens of `/dev/null` for the k descriptors reported, as W4 has it. If all succeed, it closes them and returns;
> 4. otherwise asks `fcntl(fd, F_GETFL)` of each descriptor reported, lowest first. `-1` with `EBADF` is closed. A result with the `O_PATH` bit set is open only as a path. `-1` with another error is one of the two, and which is not known. On flags without `O_PATH` it returns;
> 5. otherwise, lowest first, closes each descriptor that is not known to be closed, and puts on each reported number an epoll descriptor, `epoll_create1(EPOLL_CLOEXEC)`, which must land on that number;
> 6. where that fails, it ignores SIGPIPE and SIGXFSZ, writes one line on standard error, in one `write`, unless descriptor 2 is closed or was reported by `poll`, and exits with status 2 (W2's second paragraph);
> 7. after a `poll` that failed as step 1 says: asks `fcntl(fd, F_GETFD)` of 0, 1 and 2, all three before it opens anything. The runtime then asks the same. `-1` with `EBADF` is closed. `-1` with another error does not tell. If one of the three answers does not tell, the start returns, having opened nothing, and the runtime has all three. Otherwise, for each closed one, lowest first, it opens `/dev/null` by the runtime's calls, a `dup` of the last one opened or else `open64("/dev/null", O_RDWR)`, and leaves it open. Where the open fails it puts an epoll descriptor on that number, as step 5 does, or ends as step 6 does. Then it returns.

### The table
W4's rows A, C, D and F stay. These take the place of rows B, E, E′, G and G′. "Today" is here the command at `6e41ce0`, which has W4's start. W4's own column has the command before it, at `c3c769c`.

| | What the start finds | Its calls | It | The command ends in | Today |
| --- | --- | --- | --- | --- | --- |
| B1 | `poll` fails with `EINTR` | `poll` again | goes on from the first other answer | what that answer's row gives | the start returned; the runtime asked again, and 134 where a descriptor is closed or open only as a path and `/dev/null` cannot be opened |
| B2 | `poll` fails with an error other than `EINTR`, `EINVAL`, `ENOMEM` and `EAGAIN` | `poll` | returns | 134, whatever the descriptors: issue #95 | the same |
| B3 | `poll` fails with `EINVAL`, `ENOMEM` or `EAGAIN`, as at a limit below 3; `fcntl(F_GETFD)` calls none closed | `poll`, three `fcntl(F_GETFD)` | returns | the command line's status, each descriptor as it was | the same |
| B3′ | as B3, but `fcntl(F_GETFD)` is refused for one or more of the three, with an error other than `EBADF` | as B3 | returns, having opened nothing | what the runtime then makes of it: it asks the same again and opens `/dev/null` for each that it is told is closed. The command line's status, or 134 where such an open fails ("What stays") | the same |
| B4 | as B3, with a true answer or `EBADF` for each of the three, but one or more are closed, and `/dev/null` opens for each | as B3, then one `openat`, a `dup` for each further one, a fresh `openat` where a `dup` fails | returns, all kept | the command line's status, with `/dev/null` on each closed one; one open only as a path stays | the same |
| B5 | as B4, but an open of `/dev/null` fails | as B4, then `epoll_create1` for that one | returns, each closed one filled | the command line's status, with the placeholder there (W2); 134 where `fcntl` goes on calling a filled one closed (case 2) | 134 |
| B6 | as B5, but `epoll_create1` is refused, or its descriptor lands on another number | as B5, then, where it landed on another number, `close` of that one, and in a debug build one `fcntl(F_GETFD)` of it before (corrected on 2027-01-01: these two were not listed), then two `rt_sigaction`, one `write` if 2 is not closed, `exit_group` | ends | 2; 134 in a debug build where `fcntl` called an open one closed, so that the descriptor landed elsewhere (case 2) | 134 |
| B7 | as B3 to B6, B3′ among them, under a filter that kills `fcntl` | as B3 | is killed | 159 | 159 at the runtime's `fcntl`, if its `poll` fails as well; else the command line's status ("What gets worse", 4). 134 where the filter kills it for one or two of the three, and the runtime's open for a lower closed one fails first (corrected on 2027-01-02: this was not named; "What gets worse", 3) |
| E | as D, but step 3 fails; `fcntl` of one shows flags without `O_PATH` | as D, then `fcntl(F_GETFL)` | returns | 134: the runtime's opens fail as step 3's did. It takes a false answer of `poll` or `fcntl`, or a refused `close` of what step 3 opened on that number | the same |
| E1 | as D, but step 3 fails; `fcntl` is refused with an error other than `EBADF` | as E, then `close` of each, `epoll_create1` for each | returns, each filled | the command line's status with the placeholder there, as row F | 134 |
| E′ | as E1, under a filter that kills `fcntl` or `F_GETFL` | as E | is killed | 159 | 159; 134 where the filter kills it for one or two of the three, and it is refused for a lower one, at which the start returned (corrected on 2027-01-02: this was not named; "What gets worse", 3) |
| G | as F or E1, but `epoll_create1` is refused for one, or its descriptor lands on another number | as F or E1 up to that one, then, where it landed on another number, `close` of that one, and in a debug build one `fcntl(F_GETFD)` of it before (corrected on 2027-01-01: these two were not listed), then two `rt_sigaction`, one `write` if `poll` did not report 2, `exit_group` | ends | 2; 134 in a debug build where it landed elsewhere because `fcntl` answered falsely | 2 from F, 134 from E1; 134 in the same debug case |
| G′ | as F, E1 or B5, under a filter that kills `epoll_create1`; or as E1, under one that kills `close` | as that row | is killed | 159 | 159 from F, 134 from E1 and B5 |

### The cases that decide the design
Each was asked, or left open, by the author of the tests, who derived the expected ends from W4 without this record's text ("Validation"). The coordinator decided them.
1. **`poll` failed and `fcntl` is refused, for all three or for one of them: the start leaves all three alone.** No `close`, no placeholder and no `/dev/null`. Nothing has said that the refused one is unusable, since `poll` did not answer, and the runtime too leaves each one that `fcntl` does not call closed. To close it would close a usable standard output. After a `poll` that answered (row E1) it is right, because `poll` itself has reported that number. The others are left as well, because the refused one may be closed: what the start opens for a higher number would then land on it, the higher one would stay closed, and the runtime would open once more. Where few files may be open, that one is missing later ("Alternatives", step 7).
2. **`poll` failed and `fcntl` falsely calls an open descriptor closed.** `/dev/null` lands on another number. An answer of `EBADF` cannot be told from a true one. The start does not judge the number on which `/dev/null` lands: it keeps what it opened, and the command runs, as today, with a few more descriptors open. At a low limit on open files that is too many: "What gets worse", 2. The runtime asks of one number, fills it, and then asks of the next. Where `fcntl` answers truly, its order and the start's fill the same numbers. Only a placeholder must land where it is wanted. Where `/dev/null` cannot be opened, the end is 2 with nothing on standard error, where it was 134. Two exceptions stay 134. Where all three are closed, the placeholders land where they are wanted, and the runtime then gets the false answer about them, in both builds. And a debug build stays 134 in the other states, too: the standard library's own check of a descriptor that it closes meets the same false answer and aborts, as it does in today's row G. Where descriptor 2 is in fact open, its own line then stands on standard error, where today there is none (18 rows): `fatal runtime error: IO Safety violation: owned file descriptor already closed, aborting`. The start writes nothing. What a compiler may do under a false answer is issue #120, open.
3. **The `/dev/null` opened after a failed `poll` stays open.** To close it again, as step 3 does, would be a `close` that today's command does not make there, which is what issue #98 is about.
4. **After a failed `poll` a descriptor open only as a path stays what it is**, whether `/dev/null` opens or not. The runtime leaves it.
5. **Which question where.** `F_GETFL` is asked only of a descriptor that `poll` reported, and `F_GETFD` only after a failed `poll`.
6. **Flags without `O_PATH` for a descriptor that `poll` reported**: the start returns, as W4 has it. A descriptor that answers is not closed. It takes a false answer, or a refused `close`: step 3 has opened `/dev/null` on a closed number, its next open fails, its `close` of the first is refused, and `fcntl` then truly says that the number is open. The end is 134, as today. A test of the second author has one such start, and the reviewer ran the other way: 0 closed, 1 open only as a path, a limit of 3 and `close` refused.
7. **After a failed `poll`, a first open succeeds and a later one fails.** The first keeps `/dev/null`, and only the later one gets a placeholder. A `dup` is always of the last `/dev/null`, never of a placeholder. At a limit of 1 with 0 and 1 closed the placeholder is refused as well, and the end is 2 with a line that names 1.
8. **`EINTR`: the start asks again, as often as it comes.** It adds no way to hang, since the runtime right after it would ask as often. By `signal(7)`, a signal handler can interrupt `poll`, and `poll` is not among the calls that a stop signal interrupts without one. No handler exists before the start. So only a tracer or a filter brings it about (argued).
9. **The line is put together in a buffer of 512 bytes on the stack**, and written by one `write_all`. What a short `write` leaves goes out in another one. It has at most 191 bytes with any of the C library's error texts. One `write` is what the start asks for. Whether the line arrives in one piece is up to what standard error is. It takes no memory from the heap (counted: 0 allocations; `format!` takes 1 for the real line, by the reviewer's count). A line longer than the buffer would be cut short, and nothing would panic.

### The pinned text
This change to `tools/cli/xfsz/src/lib.rs` at `6e41ce0` gives it. To check it, from the repository's root:

```sh
sed -n '/^```diff$/,/^```$/p' docs/rfcs/0006-start-without-fcntl-or-poll.md | sed '1d;$d' | git apply
sha256sum tools/cli/xfsz/src/lib.rs
```

It gives 606 lines and 24,710 bytes, with SHA-256 `6b203961f12dd4b21b48b4133b9b0bd09683c9e2da12851b49fb2ba05ea05096`, where today's file has 498 lines and SHA-256 `172a5e8f…`. Lines that are neither blank nor comments: 386, where there were 327; the diff adds 88 and removes 29. From `// The entry point of the statically linked command` to the end of the file nothing differs, so ADR-0017's U1 is not touched. `rustfmt --check --edition 2024` passes it, and clippy with `-D warnings` and rustdoc with `-D warnings` pass on the workspace with it (1.100.1). The runs under "Validation" are of the two programs built from this text by the release recipe's flags.

In the implementing step, a byte of this file that differs is an amendment of this record.

```diff
--- a/tools/cli/xfsz/src/lib.rs
+++ b/tools/cli/xfsz/src/lib.rs
@@ -1,24 +1,30 @@
 //! The one crate of the workspace that may use `unsafe` (ADR-0011 X3, as
-//! amended by ADR-0012 and ADR-0017): the call that ignores SIGXFSZ, the
-//! start of the `vertex` command, which runs before the Rust runtime's, and
-//! the entry point of the statically linked command, which runs before the
-//! C library's start.
+//! amended by ADR-0012, ADR-0017 and RFC-0006): the call that ignores
+//! SIGXFSZ, the start of the `vertex` command, which runs before the Rust
+//! runtime's, and the entry point of the statically linked command, which
+//! runs before the C library's start.
 //!
 //! Before `main`, the Rust runtime asks `poll` which of descriptors 0, 1 and
 //! 2 are closed or opened with `O_PATH`. It opens `/dev/null` once for the
 //! first of those and duplicates it for the others, opening it again where a
 //! duplicate fails, and it ends the process with SIGABRT when an open fails
 //! (issues #69 and #79). The start runs first, from `.init_array`, makes the
-//! same `poll`, and does one of five things:
+//! same `poll`, and does one of six things:
 //!
-//! - when `poll` fails, or reports all three usable, it returns, having made
-//!   no other call;
+//! - when `poll` reports all three usable, it returns, having made no other
+//!   call, and so it does when `poll` fails, unless as in the next case;
+//! - when `poll` fails with an error after which the runtime asks `fcntl`
+//!   instead, it asks the same first, opens `/dev/null` for each that is
+//!   closed, as the runtime would, and leaves it open, and puts an epoll
+//!   descriptor where that open fails; but where `fcntl` answers for one
+//!   with an error other than `EBADF`, it returns without opening anything
+//!   (RFC-0006);
 //! - when the runtime's opens of `/dev/null` would succeed, it returns, and
 //!   the runtime does what it does without it;
-//! - when `fcntl` does not show each descriptor `poll` reported to be closed
-//!   or opened with `O_PATH`, it returns, and the runtime decides;
+//! - when `fcntl` shows one that `poll` reported to be open without
+//!   `O_PATH`, it returns, and the runtime decides;
 //! - otherwise it puts an epoll descriptor of its own, close-on-exec, on
-//!   each of the three that is closed or opened with `O_PATH`, lowest first;
+//!   each of the three that `poll` reported, lowest first;
 //! - when that cannot be done either, it ends the process with status 2,
 //!   after one line on standard error if standard error is usable.
 //!
@@ -50,10 +56,16 @@
     /// runtime nor filled: neither 0 nor 1 (section 6.3, C12).
     const CANNOT_START: i32 = 2;
 
+    /// Room for the line of [`end`], which has fewer than 200 bytes with any
+    /// error text of the C library.
+    const LINE_BYTES: usize = 512;
+
     /// Called once by the C library, before the Rust runtime's start.
     pub extern "C" fn run() {
-        let Some(invalid) = linux::invalid_standard_descriptors() else {
-            return;
+        let invalid = match linux::invalid_standard_descriptors() {
+            Ok(invalid) => invalid,
+            Err(error) if linux::runtime_asks_fcntl(&error) => return fill_as_the_fallback(),
+            Err(_) => return,
         };
         let count = invalid.iter().filter(|invalid| **invalid).count();
         if count == 0 {
@@ -70,8 +82,44 @@
         }
     }
 
-    /// What each of the three is, when `fcntl` shows each that `poll`
-    /// reported to be closed or opened with `O_PATH`; `None` otherwise.
+    /// Where `poll` fails as it does under a low limit on open files, the
+    /// runtime asks `fcntl(F_GETFD)` of 0, 1 and 2 in turn, opens `/dev/null`
+    /// for each that is closed before it asks of the next, and ends the
+    /// process where an open fails. This does it first, asks of all three
+    /// before it opens, and puts a placeholder where an open fails
+    /// (RFC-0006). Where one answer is an error other than `EBADF`, it opens
+    /// nothing and the runtime has all three: that one may be closed, and
+    /// what is meant for a higher number would land on it. Otherwise, if the
+    /// answers are true, each lands on its own number and the runtime finds
+    /// none closed. What is opened here stays open. One open only as a path
+    /// is left: no `poll` has called it unusable, and the runtime leaves it.
+    fn fill_as_the_fallback() {
+        let [Some(first), Some(second), Some(third)] = [0, 1, 2].map(linux::is_closed) else {
+            return;
+        };
+        let closed = [first, second, third];
+        let mut opened: Option<Made> = None;
+        for (fd, closed_here) in (0..).zip(closed) {
+            if !closed_here {
+                continue;
+            }
+            if let Some(duplicate) = opened.as_ref().and_then(|made| made.duplicate().ok()) {
+                duplicate.keep();
+            } else if let Ok(null) = Made::open_null() {
+                if let Some(before) = opened.replace(null) {
+                    before.keep();
+                }
+            } else if let Err(error) = put_placeholder(fd) {
+                end(fd, &error, !closed[2]);
+            }
+        }
+        if let Some(opened) = opened {
+            opened.keep();
+        }
+    }
+
+    /// What each of the three is; `None` when `fcntl` shows one that `poll`
+    /// reported to be open without `O_PATH`.
     fn classify(invalid: [bool; 3]) -> Option<[Seen; 3]> {
         let mut seen = [Seen::Usable, Seen::Usable, Seen::Usable];
         for (fd, (slot, invalid)) in (0..).zip(seen.iter_mut().zip(invalid)) {
@@ -119,14 +167,19 @@
                 Seen::Closed => {}
                 Seen::Path(path) => path.close(),
             }
-            let placeholder = linux::placeholder().map_err(|error| (fd, error))?;
-            if placeholder.as_raw_fd() != fd {
-                let error = io::Error::other("the placeholder landed on another number");
-                return Err((fd, error));
-            }
-            // Kept open on its number until the process ends.
-            let _kept: c_int = placeholder.into_raw_fd();
-        }
+            put_placeholder(fd).map_err(|error| (fd, error))?;
+        }
+        Ok(())
+    }
+
+    /// Puts a placeholder on `fd`, the lowest free number.
+    fn put_placeholder(fd: c_int) -> io::Result<()> {
+        let placeholder = linux::placeholder()?;
+        if placeholder.as_raw_fd() != fd {
+            return Err(io::Error::other("the placeholder landed on another number"));
+        }
+        // Kept open on its number until the process ends.
+        let _kept: c_int = placeholder.into_raw_fd();
         Ok(())
     }
 
@@ -136,11 +189,17 @@
     fn end(fd: c_int, error: &io::Error, standard_error: bool) -> ! {
         linux::ignore_write_signals();
         if standard_error {
+            // Put together first, so that it is one write, and not on the
+            // heap, which may be what the system has none of.
+            let mut line = [0; LINE_BYTES];
+            let mut rest = &mut line[..];
             let _ = writeln!(
-                io::stderr(),
+                rest,
                 "vertex: cannot start: descriptor {fd} is closed or open only as a path, and \
                  neither /dev/null nor a placeholder can be put on it: {error}"
             );
+            let unused = rest.len();
+            let _ = io::stderr().write_all(&line[..LINE_BYTES - unused]);
         }
         std::process::exit(CANNOT_START)
     }
@@ -164,12 +223,20 @@
     /// `poll`'s report of a descriptor that is not open (or opened with
     /// `O_PATH`, which `poll` does not see).
     const POLLNVAL: c_short = 0x20;
+    /// `fcntl`'s command that reads the descriptor's flags.
+    const F_GETFD: c_int = 1;
     /// `fcntl`'s command that reads the status flags.
     const F_GETFL: c_int = 3;
     /// `open`'s flag for reading and writing.
     const O_RDWR: c_int = 2;
     /// The error of a descriptor that is not open.
     const EBADF: i32 = 9;
+    /// The error of `poll` after which the runtime asks `poll` again.
+    const EINTR: i32 = 4;
+    /// The errors of `poll` after which the runtime asks `fcntl`.
+    const EAGAIN: i32 = 11;
+    const ENOMEM: i32 = 12;
+    const EINVAL: i32 = 22;
     /// The status flag of a descriptor opened with `O_PATH`.
     const O_PATH: c_int = 0o1000_0000;
     /// `epoll_create1`'s flag for close-on-exec.
@@ -228,22 +295,55 @@
     }
 
     /// Which of descriptors 0, 1 and 2 `poll` reports invalid, asked as the
-    /// runtime asks next: the three, no events, timeout 0. `None` when
-    /// `poll` fails, whatever the error.
-    pub fn invalid_standard_descriptors() -> Option<[bool; 3]> {
+    /// runtime asks next: the three, no events, timeout 0, and again after
+    /// `EINTR`.
+    pub fn invalid_standard_descriptors() -> io::Result<[bool; 3]> {
         let mut entries = [0, 1, 2].map(|fd| PollEntry {
             fd,
             events: 0,
             revents: 0,
         });
-        // SAFETY: `entries` is an array of three entries laid out as the C
-        // library's, alive across the call; `poll` reads the three and
-        // writes only their `revents`, and touches no other memory.
-        let result = unsafe { poll(entries.as_mut_ptr(), 3, 0) };
-        if result == -1 {
-            return None;
-        }
-        Some(entries.map(|entry| entry.revents & POLLNVAL != 0))
+        loop {
+            // SAFETY: `entries` is an array of three entries laid out as the
+            // C library's, alive across the call; `poll` reads the three and
+            // writes only their `revents`, and touches no other memory.
+            let result = unsafe { poll(entries.as_mut_ptr(), 3, 0) };
+            if result != -1 {
+                return Ok(entries.map(|entry| entry.revents & POLLNVAL != 0));
+            }
+            let error = io::Error::last_os_error();
+            if error.raw_os_error() != Some(EINTR) {
+                return Err(error);
+            }
+        }
+    }
+
+    /// Whether the runtime, after this error of `poll`, asks `fcntl`.
+    pub fn runtime_asks_fcntl(error: &io::Error) -> bool {
+        matches!(error.raw_os_error(), Some(EINVAL | ENOMEM | EAGAIN))
+    }
+
+    /// The answer of `fcntl` to `command`, `F_GETFD` or `F_GETFL`.
+    fn flags(fd: c_int, command: c_int) -> io::Result<c_int> {
+        // SAFETY: neither command takes a third argument; the call reads
+        // the flags of a descriptor number, any number, and touches no
+        // memory.
+        let flags = unsafe { fcntl(fd, command) };
+        if flags == -1 {
+            Err(io::Error::last_os_error())
+        } else {
+            Ok(flags)
+        }
+    }
+
+    /// Whether `fd` is closed, asked as the runtime asks after `poll` failed.
+    /// `None` is an error that does not tell.
+    pub fn is_closed(fd: c_int) -> Option<bool> {
+        match flags(fd, F_GETFD) {
+            Ok(_) => Some(false),
+            Err(error) if error.raw_os_error() == Some(EBADF) => Some(true),
+            Err(_) => None,
+        }
     }
 
     /// What one of descriptors 0, 1 and 2 is when the start looks at it.
@@ -252,41 +352,37 @@
         Usable,
         /// Not open.
         Closed,
-        /// Open with `O_PATH`, so neither readable nor writable.
+        /// Open with `O_PATH`, so neither readable nor writable; or, where
+        /// `fcntl` is refused, either that or not open.
         Path(Path),
     }
 
-    /// One of descriptors 0, 1 and 2, found open with `O_PATH`.
+    /// One of descriptors 0, 1 and 2, which `poll` reported invalid and
+    /// `fcntl` did not show to be closed, or open without `O_PATH`.
     pub struct Path(c_int);
 
     impl Path {
-        /// Closes it.
+        /// Closes it, where it is open.
         pub fn close(self) {
             drop(Made(self.0));
         }
     }
 
     /// What `fd`, which `poll` reported invalid, is: closed when `fcntl`
-    /// gives `EBADF`, a path when its flags hold `O_PATH`, and `None` for
-    /// anything else, which the start leaves to the runtime.
+    /// gives `EBADF`, a path when its flags hold `O_PATH`, one of the two
+    /// when `fcntl` is refused with another error, and `None` for flags
+    /// without `O_PATH`, which the start leaves to the runtime.
     pub fn invalid_descriptor(fd: c_int) -> Option<Seen> {
-        // SAFETY: `F_GETFL` takes no third argument; the call reads the
-        // flags of a descriptor number, any number, and touches no memory.
-        let flags = unsafe { fcntl(fd, F_GETFL) };
-        if flags == -1 {
-            return match io::Error::last_os_error().raw_os_error() {
-                Some(EBADF) => Some(Seen::Closed),
-                _ => None,
-            };
-        }
-        if flags & O_PATH != 0 {
-            Some(Seen::Path(Path(fd)))
-        } else {
-            None
-        }
-    }
-
-    /// A descriptor the start made or found, closed when dropped.
+        match flags(fd, F_GETFL) {
+            Err(error) if error.raw_os_error() == Some(EBADF) => Some(Seen::Closed),
+            Err(_) => Some(Seen::Path(Path(fd))),
+            Ok(flags) if flags & O_PATH != 0 => Some(Seen::Path(Path(fd))),
+            Ok(_) => None,
+        }
+    }
+
+    /// A descriptor the start made or found, closed when dropped, unless
+    /// [`Made::keep`] leaves it open.
     pub struct Made(c_int);
 
     impl Made {
@@ -319,15 +415,27 @@
                 Ok(Made(fd))
             }
         }
+
+        /// Leaves it open on its number until the process ends.
+        pub fn keep(self) {
+            std::mem::forget(self);
+        }
     }
 
     impl Drop for Made {
         fn drop(&mut self) {
             // SAFETY: a `Made` holds a descriptor `open_null` or `duplicate`
-            // made, or one of 0, 1 and 2 found open with `O_PATH`, which no
-            // Rust object owns before the runtime starts: the standard
+            // made, or one of 0, 1 and 2 that `poll` reported invalid and
+            // `fcntl` did not show usable: open with `O_PATH`, or not open,
+            // where the call fails and changes nothing. No Rust object owns
+            // one of the three before the runtime starts: the standard
             // library's `Stdin`, `Stdout` and `Stderr` do not own theirs.
-            // Each `Made` is dropped once, so each is closed once.
+            // Each `Made` is dropped at most once, and the process has one
+            // thread, so no descriptor that another holds is closed. That
+            // assumes that nothing else opens or closes descriptors here: no
+            // signal handler, and no thread of a library loaded before. The
+            // call is not repeated after an error: after `EINTR`, Linux has
+            // freed the number.
             let _ = unsafe { close(self.0) };
         }
     }
```

### How the test of the sources changes
- `source_rules/pinned.rs`: its copy of `lib.rs` becomes the pinned text above, and its module comment names RFC-0006 beside ADR-0017.
- `rules_start_tests.rs` and `rules_entry_tests.rs`: the same counts on other lines. `unsafe` nine times, on 256, 276, 294, 310, 331, 398, 411, 439 and 447; `unsafe_code` on 211; `link_section` on 276; `global_asm` on 471.
- No rule changes. No name moves into or out of a list, and no count changes.
- `start_mutation_cases.rs` holds a test of W4's old row B, `where_poll_fails_the_start_makes_no_call_but_its_poll_and_leaves_each_descriptor_to_the_runtime`. It asserts what this record changes and goes; the tests of the new rows take its place ("Validation"). It is the only one that goes. `a_placeholder_that_lands_on_another_number_ends_the_command_as_a_refused_one` (line 558) stays: it makes the first `F_GETFL` answer `EBADF`, and step 4 still asks that where `poll` has answered.

## Grammar/type/ABI/IR impact
None on the grammar, the types, the ABI or the IR. No sentence of the specification changes. Section 6.3 already gives what the command then does: a closed descriptor is "still as it was", holds `/dev/null`, or holds a file of the compiler's own, and status 2 with one line is for a compiler that can put neither there. Where the command departs from section 6.3, today or after this change, "What gets worse" and "What stays" say so: each is the command's departure and no change of the text.

## The texts
### What the records then read
None of these is edited in place before the code changes: until the implementing step merges, each is true as it stands. This pull request puts one pointer into each of the four records ("What acceptance applies"). The implementing step brings the sentences below up to date where they speak in the present tense of the command.

| | Record, line | Now | Then |
| --- | --- | --- | --- |
| 1 | ADR-0012, 302, W2, what the fix leaves | "or `poll` fails, the fixed command's start returns"; it fills where "`fcntl` shows each such descriptor closed or open only as a path" | after a `poll` that failed with `EINVAL`, `ENOMEM` or `EAGAIN` the start fills each descriptor that `fcntl` calls closed, with `/dev/null` or the placeholder, and leaves one open only as a path; but where `fcntl` is refused for one of the three it fills none and returns. After a `poll` that answered, it fills each that `poll` reported, also where `fcntl` is refused. "What gets worse" is added to the filters that follow |
| 2 | 331 to 333 and 338, W2's text part by part | "Rows B and D" leave a descriptor; `/dev/null` is there "by the runtime"; the placeholder is rows F and G; "Rows E and E′, where the start returns and the runtime aborts" do not meet the second paragraph | rows B2 to B5, B3′ among them, and D leave one, a closed one only where `fcntl` is refused as well (but see "What stays", the last); `/dev/null` is there by the runtime or, in B4, by the start; the placeholder is rows B5, E1, F and G; the second paragraph's case is rows B6 and G, whose open of `/dev/null` is step 7's or step 3's. Row E is left only under a false answer or a refused `close`. Row B3′ can end with 134, and does not meet the second paragraph where it does |
| 3 | 339 | the line goes out "only where `poll` did not report descriptor 2", "in eight `write` calls" | after a failed `poll`, where `fcntl` did not call 2 closed: one open only as a path gets the line, and it is lost. One `write` |
| 4 | 48 and 960, the question to the owner on `fcntl` | withdrawn: the start "makes none where today's command runs" (48), and "is killed in no row where today's runs" (960) | that reason ends with "What gets worse", 4. "Owner decision" says what becomes of the question |
| 5 | 496 | `EINTR` among "Argued, not run" | run, and the property does not hold there: "What gets worse", 5 |
| 6 | 498 to 501, the cases by count | three | those of "What gets worse" as well |
| 7 | ADR-0012, 465 to 472, W4's steps | steps 1, 4, 5 and 6, and "It calls `fcntl` and `epoll_create1` only after its opens of `/dev/null` have failed" | the seven steps above; "It calls `fcntl` only after a failed `poll` or after its opens of `/dev/null` have failed, and `epoll_create1` only after an open of `/dev/null` has failed" |
| 8 | 474, what the runtime does | nothing on `EINTR` | adds: "Where `poll` fails with `EINTR`, it asks `poll` again" |
| 9 | 476, how it tells closed from a path | "any other, such as `EPERM` or `ENOSYS` from a filter, makes the start return, and the runtime decides as today" | "any other leaves open which of the two it is; the start then closes the number and fills it, since `poll` has reported it". And: "After a `poll` that failed nothing has been reported. There any other error for one of the three makes the start return" |
| 10 | 483, 486, 487, 489 and 490 | rows B, E, E′, G and G′ | the table above. Its word "Today" means the command at `6e41ce0`, and W4's the one at `c3c769c`: where the rows stand together, the column says which |
| 11 | 492 | "Rows A to D are every path where today's command does not abort", "Rows E to G are reached only where step 3 failed" | of W4's rows as they were. Then also B3, B3′ and B4, where the start repeats the runtime's `fcntl(F_GETFD)`, and in B4 its `openat` and `dup`, and adds no call |
| 12 | 503 to 508, "Its cost" | the three cases in which today's abort stays | the first case, 504, is gone. Of the second and the third, 505 and 506, row B3′ stays: `poll` fails, by a policy or at the limit, and a policy refuses `fcntl` for one or two of the three and not for a closed one. That is issue #69's. Issue #79 has no case left here. The other ends that stay are under "What stays" above |
| 13 | 512, "New only where today's command aborts (rows E to G)" | `fcntl(0\|1\|2, F_GETFL, ·)` and the calls after it | of those, still so. `fcntl(0\|1\|2, F_GETFD)` is repeated after a failed `poll`, with the runtime's numbers and arguments |
| 14 | 538 and 896 to 900, the exception's text and its counts | W4's, as ADR-0017 changed them | the pinned text above and its lines |
| 15 | 892, what `linux` holds | "`fcntl(fd, F_GETFL)` for a descriptor `poll` reported"; "`close` of a descriptor the start made or found open only as a path" | "`fcntl(fd, F_GETFL)` for a descriptor `poll` reported, or `fcntl(fd, F_GETFD)` for 0, 1 and 2 after `poll` failed", which is one call in the text; "`close` of a descriptor the start made, or that `poll` reported and `fcntl` did not show closed or usable" |
| 16 | 915, 916 and 1080 | "nine constants" | "fourteen constants" |
| 17 | 930, 931, 933, 934, 936, 937 and 940 to 943, the safety argument | W4's; among it `fcntl` "called with two arguments, because `F_GETFL` takes none", `/dev/null` closed "before the start returns", a path that "is open (`fcntl` found it)", and "no arithmetic that can overflow" | with the changes of "The safety argument, where it changes": `F_GETFD` takes none either; step 7's `/dev/null` stays open; `poll` reported it and `fcntl` may have been refused, so the guard of 936, that `fcntl` has shown the number open only as a path, is given up there; one subtraction that cannot pass zero |
| 18 | 948, "Today's aborts that B2R keeps" | the bullet | gone, but for row B3′, as in row 12: issue #69 stays open for it. Issue #79 stays open for a refused `close` at a limit of 3 or 4 alone. What else stays is under "What stays" |
| 19 | 949, `epoll_create1` killed | rows E′ and G′ | with more cases in G′ |
| 20 | 952, issue #94, on the static command: "row B's 134" at a limit of 1 or 2 | 134 | 2; but 134 as before under a policy that refuses `fcntl` for one or two of the three (row B3′) |
| 21 | 953 and 1044, issue #96 | "written in eight `write` calls" | gone: one `write` |
| 22 | 957, "**Not run:** `ENFILE`, `ENOMEM` and `EINTR` at the start" | not run | `EINTR` of `poll` was run, by a tracer, for this record |
| 23 | 990, "a wish to fill in the states where B2R keeps today's abort" | a condition | done, but for row B3′. Elsewhere no such way was needed. There a refused `fcntl` leaves nothing to tell by |
| 24 | 1027 and 1029, the calls that the start repeats | "open of `/dev/null`, a `dup` or a `poll`" | "…, a `poll` or, after a `poll` that failed, an `fcntl`". And in 1029, after "(below)": "or where one makes `fcntl` or `dup` answer falsely, above all where few files may be open" |
| 25 | 1031, the limitation for a user, its second paragraph, first sentence | the command puts a placeholder "on each such descriptor" | adds: "Where `poll` has failed, it does so only for a closed one: one open only as a path stays as it is. Where `fcntl` is refused for one of the three as well, it puts none on any: each closed one is left to the Rust runtime. It opens `/dev/null` for it, or ends the command where that fails; one whose own `fcntl` is refused it leaves closed, and the command runs where nothing else fails" |
| 26 | the same paragraph, last sentence | "The command does not do this, and is ended by SIGABRT as before, where a policy refuses `fcntl` or makes `poll` fail, or the limit on open files is 1 or 2, and in an ordinary start at a limit of 0 …" | "The command does not do this, and is ended by a signal, where `poll` fails, as it does at a limit of two open files or fewer, and a policy refuses `fcntl` for one or two of the three descriptors and not for a closed one; where a policy refuses `poll` with an error other than `EINTR`, `EINVAL`, `ENOMEM` and `EAGAIN`; where one kills a call that the command makes there; in some cases where one makes a call answer falsely; and in the cases that follow" |
| 27 | 1041, 1042 and 1048, "What remains" | the policies on `fcntl` and `poll`, and the limits; `epoll_create1` killed; "SIGABRT, status 134" at a limit of two or fewer | 1041 is narrowed to row B3′ and stays under issue #69: "where `/dev/null` cannot be opened for a closed descriptor, `poll(2)` fails with `EINVAL`, `ENOMEM` or `EAGAIN`, by a policy or at a limit of two open files or fewer, and a policy refuses `fcntl(2)` for one or two of the three descriptors and not for that one: SIGABRT, status 134 from dash, as today: issue #69". What 1041 says of V1 stays, for this case: at a limit with `/dev` in place, without `/dev/null`, and at a full table. Its last clause, the `ENFILE` form, stays for this case and for the race, and whether it counts under W3 is the owner's. Issue #79 stays in the list, in an entry of its own, for a refused `close` at a limit of 3 or 4 (corrected on 2027-01-01: this said "Issue #79 leaves the list", against rows 18 and 49). 1042 stays. In 1048 it is status 2, but for this same case. "What gets worse" is added, each item with its issue |
| 28 | 1050, the departures from C13 | the list | its first sentence stays true in row B3′: with standard error closed and 0 and 1 open, SIGABRT there departs from C13. Added are those that "What gets worse" names |
| 29 | ADR-0016, 96 and 97, rows E and B at a full table, and 598 | 134 without a race | row E: 2. Row B: 2, but 134 as before where a policy also refuses `fcntl` for one or two of the three and not for the closed one (row B3′). That is without a race, by reading; it was not run. The race stays |
| 30 | ADR-0016, 590, the limitation for a user | "and is ended by SIGABRT where the limit leaves its runtime no descriptor: in some starts at limits of 0, 1 and 2 …, and under a filter that refuses a `close` (issue #98)" | "and is ended by SIGABRT in some starts: under a filter that refuses a `close` (issues #79 and #98); at limits of 0, 1 and 2, under a policy that refuses `fcntl` for one or two of the three descriptors (issue #69), or a tool that refuses one call of `fcntl` by its count (issue #98); and, where few files may be open, under a policy that makes a call answer falsely, so that `fcntl` calls an open descriptor closed or a closed one open, or `dup` reports a duplicate that it did not make (issue #120)" |
| 31 | ADR-0016, 597, whether row 12 in `absent` counts under W3 | a question before the release | without a policy the end is status 2, and nothing is left to ask. Under a policy that refuses `fcntl` for one or two of the three (row B3′) it is 134 as before, and the question stays |
| 32 | ADR-0017, 69 and 95 to 103, the pinned text | 498 lines, `172a5e8f…` | this record's text. The entry in it is ADR-0017's, byte for byte |
| 33 | ADR-0017, 80 and 401, the counts' lines | 189 to 339, 152, 209 and 363 | the lines above |
| 34 | ADR-0012, 270, standard error closed | "where the start leaves it to the runtime, the command is ended by SIGABRT as today" | so only where "What stays" and "What gets worse" say it |
| 35 | 472, where the start returns | "the runtime does what it does today, unless a filter refused step 3's `close`" | "…, or step 7 has filled a descriptor: then the runtime finds fewer of them closed" |
| 36 | 531, the option B2L | its three cases at a limit of one, "which B2R leaves to the runtime" | step 7 takes them, also without `getrlimit`, but in row B3′. The option is still not needed: the limit does not tell either which descriptor is closed |
| 37 | 950, issue #81 | a policy that kills a call the fix adds reaches it where today's command runs "only by step 3's `close`" | also by the calls that step 7 repeats: "What gets worse", 4 and 6 |
| 38 | 951 and 1043, issue #95 | "another error", after the list in 1041; in 951 "an error other than `EINVAL`, `ENOMEM` or `EAGAIN`", which leaves out that the runtime asks again after `EINTR` | "an error other than `EINTR`, `EINVAL`, `ENOMEM` and `EAGAIN`", in both |
| 39 | ADR-0016, 496, row 12 in `absent` | an abort with two causes, which "ADR-0012 keeps … among #69's and #79's cases" | status 2, with the line where standard error is usable, and nothing is left to decide. Under a policy that refuses `fcntl` for one or two of the three (row B3′) the abort stays, and is as undecided as before |
| 40 | ADR-0017, 400, 402 and 404, its items 1, 3 and 5 | what the file, the test's copy and the pinned text are since: "the text ADR-0017 gives" | of VTX-035's step. Since this record's step they are this record's |
| 41 | ADR-0012, 1090, what W4 adds to a start | "`fcntl` and `epoll_create1` only where today's runtime aborts" | `epoll_create1` only there; `fcntl(F_GETFD)` also after a `poll` that failed |
| 42 | ADR-0016, 619, the `ENFILE` form of the abort | among the ways to it are "the race, row E at a full table and row B at a full table" | of these the race, and row B's form where `fcntl` is refused for one or two of the three (row B3′), as in row 29 |
| 43 | ADR-0012, 464, W4's answer | the official command has "this start in it unchanged, by ADR-0015's option A" | so of VTX-035's step. Since this record's step the start in it is the one that this record gives |
| 44 | ADR-0012, 987 and 1070, the statically linked command's entry | it does not replace W4's start, which runs after it "unchanged" and "stays as it is" | it still does not replace it, and the start still runs after it. That the start is unchanged is so of VTX-035's step |
| 45 | ADR-0015, 219, option A | "W4's start (B2R) kept as it is" | so of VTX-035's step, which kept it. Since this record's step it is W4's start as this record amends it |
| 46 | ADR-0015, 258, condition 4 | "W4's start stays as it is" | the condition stands as it was met. Beside it: "VTX-035 kept it. RFC-0006 has changed it since" |
| 47 | ADR-0015, 269, "B2R stays" | to reach "row B and the other aborts W4 keeps" is "a separate question", and D3 would do it in assembly | the separate question is answered by this record, in the start itself and without assembly, but for row B3′. The entry still does not replace the start |
| 48 | ADR-0015, 152, in V5 | "Only an entry that does the whole start (D3) would reach row B" | W4's start reaches it, as in row 47. The counts of V5 stay |
| 49 | ADR-0012, 1097, what the fix does not remove | "departures, each with its issue (#69, #79, #95, and #98's cases …)" | #69 for row B3′ alone, #79 for a refused `close` at a limit of 3 or 4 alone, #95, #98's cases with those that "What gets worse" adds, and #120's |
| 50 | ADR-0016, 418 | "ADR-0012 counts row B among the cases where issues #69 and #79 are not fixed" | so of W4's row B. Of it row B3′ is left, under issue #69 |
| 51 | `tools/cli/src/report.rs`, 93 to 95, a comment | for a standard output closed at the start "the runtime has put `/dev/null`, or the start a placeholder that refuses writes, in its place" | adds that the start may have put `/dev/null` there as well, and that it stays closed where `poll` failed and `fcntl` was refused for it. No code there changes |

- **ADR-0011 stays as W4 and U1 have it.** X3 lists nine `unsafe`, seven foreign functions, one structure and one `global_asm!`, and all of that is unchanged. What it says of the calls' arguments and of the constants is said through W4's sentences, rows 15 and 16.
- **ADR-0015 gets notes, and no sentence of it is reworded.** The owner chose from that record. So the implementing step changes it only so:
  - Beside each of the four sentences of rows 45 to 48 (lines 152, 219, 258 and 269) it puts a dated note that names RFC-0006, in the form that the other accepted records get. The decision of its day stays readable.
  - What records the owner's answers is not touched: "The answers", "Decision authority", and every quoted word. Line 219 is the option that the owner chose. Its note says what has changed since and by which record, and does not reword the option.
  - The owner is told of the notes ("Owner decision").
- **ADR-0015, condition 4.** The owner chose option A, and "W4's start stays as it is" is one of its conditions. By this record's reading, the condition bound VTX-035 and no later change: ADR-0015 says that "conditions 2 to 4 bind the task that implements A" (line 263), and that task kept the start and is done. This record changes the start from now on. The reading is this record's and not the owner's, so the owner is told of it ("Owner decision").
- **ADR-0015, V5**, counts 134 at the limits, and lines 228, 246, 273, 296, 303, 304, 316 and 330 rest on that. It is a measurement of the command of that day, and stays one.
- **Evidence of an earlier revision stays as it is**, `docs/handoffs/VTX-011-conformance.md` among it. If this is released, its questions to the owner change as follows, and VTX-011's list is written again before they are put:
  - Questions 2 (a), 2 (c) and 2 (e) are narrowed and do not fall away. They stay where `poll` fails, by a policy or at the limit, and a policy refuses `fcntl` for one or two of the three descriptors (row B3′).
  - Question 2 (b) stays for the race and for row B3′.
  - Question 2 (d) stays, with the cases of "What gets worse", 3.
  - Question 1 gains cases: "What gets worse", 1, 4 to 7 and 9.
  - Question 3 stays.
  - Question 4 loses its case.
  - Question 5 gains cases: "What gets worse", 2 and 8, and the `dup` of "What stays".
- **Four cases are missing from VTX-011's list, whether or not this is released** (corrected on 2027-01-01: this said two, without the last two below). The coordinator writes all four into it before it is put to the owner ("Follow-up"):
  - a letter of question 2 for the 75 starts a build that end with 134 where a `close` is refused at a limit of 3 or 4 ("What stays"). They are issue #79's case: ADR-0012, line 971, has the state, and the command before W4 crashed in it with no policy at all. Question 1 is not about them, since it speaks of ends where that command ran;
  - a question on issue #141, the departure in `build` ("What stays", the last);
  - the 76 starts that end with 134 where `poll` fails with `EINVAL` the first time only, a descriptor is open only as a path, and there is no `/dev/null` ("What stays", under issue #98's cases). If this is released, question 2 (c) narrows to row B3′, and then no question names them;
  - `check` of a standard stream that reads the list of the process's own memory as its source, where `poll` fails, `fcntl` is refused for a closed descriptor and `close` is refused (issue #152; "What stays", the last).

**What acceptance applies.** This pull request adds one pointer to each of ADR-0011 (under X3's "Amended since acceptance"), ADR-0012 (W4's status, and the limitation for a user), ADR-0016 (its limitation for a user) and ADR-0017 ("The pinned text"). Each says that the code is as before until VTX-049's implementing step merges.

### The charter and the harness
- **No governance file becomes false.** None names the start, `poll` or `fcntl`.
- **No file of the harness becomes false.** `.claude/skills/vertex-task/SKILL.md` (line 23), `.claude/skills/vertex-review/SKILL.md` (line 25), `.claude/agents/vertex-implementer.md` (line 7) and the comments of the root `Cargo.toml` say that X3 stands "as ADR-0012's W4 and ADR-0017's U1 amend it". This record amends W4 itself, so that stays right.
- **`tools/cli/xfsz/Cargo.toml` stays**, and with it the test's copy of it.

## Alternatives
Against `PILLARS.md`'s order: security and correctness, performance, developer experience, maintainability, independence. No option adds a call to a start with all three descriptors usable, or to one where `/dev/null` opens and `poll` answers, so none differs there in performance. Only (d) was built, with three ways to do its step 7.

**(a) Leave W4 as it is.** Correctness: the ends above stay SIGABRT with no message. It costs nothing, and is what holds if this record is refused.

**(b) Row E alone**: where `poll` has reported a descriptor and `fcntl` is refused, put the placeholder there too. A few lines. Issues #69 and #79 stay for a failed `poll` and for the limits of 0, 1 and 2.

**(c) Rows E and B.** The ends above are gone, but for what "What stays" names.

**(d) (c), with the line in one `write`.** Recommended. Issue #96 goes too. The decision, the reviews and the measurements are those of (b), since each changes the same pinned text.

**Step 7, three ways.** They differ only where what the start opens lands on another number than the one it was meant for. Each was built and run ("Validation", "The three ways").
- **Fill each closed one, whatever `fcntl` says of the others, and keep what was opened.** This was the record's first text, which a specification guardian and the reviewer have read. Not taken: with 0 and 1 closed, a limit of two open files and `fcntl` refused for 0, `check` of a right program gives 0 today and gave 2 with it. With that refusal and `poll` failing, other starts went from 2 to 134. The sentence then in requirement 1, that no lasting refusal does this, was false. The guardian and the reviewer each found such a start.
- **The same, but give back what lands elsewhere, and return.** Not taken, because it adds a second place with a fault that the start has in one place today. Where `dup` says 0 and has made nothing, the start takes 0 for its own duplicate and closes it, though it did not open it. Step 3 does this where `poll` answers, in today's start and in this one ("What stays"). This design does it after a failed `poll` too: with 1 and 2 closed, `check /dev/stdin` of a right program gives 0 today and gave 1 with it. Under refusals no start that works changed, and fewer starts stayed at 134 than with the way taken.
- **Open nothing where `fcntl` is refused for one of the three.** Taken. It has no start that works today and changes under a lasting refusal, and after a failed `poll` it closes nothing. Its price is under "What stays": where `fcntl` is refused for one or two of the three, starts that end with 134 today go on doing so.

**(e) Fill, after a failed `poll`, whatever is not usable**, as B2S did. Rejected again, for W4's reason (F4): a descriptor open only as a path is one that the runtime then leaves, and a path that names it still reaches the file.

**(f) Replace the runtime's start** (`no_main`). It alone would end #95. W4 lists it under "Designs not taken" (line 534), with what the command would lose. Not weighed again here.

## Rationale
- **Correctness comes first, and (d) ends more of these aborts than any other option weighed here.** What it leaves is under "What stays". An end by SIGABRT tells the user nothing. Status 2 with its line says what is wrong.
- **The start decides nothing new.** After a failed `poll` it asks the runtime's question, by the runtime's call, and, where `fcntl` answers truly, fills just what the runtime would. After a `poll` that answered, it already filled both kinds of unusable descriptor and only declined to do so when it could not name the kind.
- **Why no lasting refusal changes a start that works.** Take a start that runs today, and a policy that treats equal calls alike: a call with the same arguments is always refused, always kills, or is always answered truly.
  - `poll` answers. Step 3 makes the runtime's opens of `/dev/null`, all held at once. If the runtime's succeed, these succeed too, and the start returns. That is W4's start, unchanged. If one fails, both starts ask `fcntl(F_GETFL)`, and there are three cases:
    - It kills: then it kills today's command as well.
    - Every answer is true and none is a refusal. Then this start makes W4's calls in W4's order, but for the line, which goes out in one `write`. It fills the descriptors, returns, or ends with status 2, as today's does. Starts that work today are among these: with 0 closed and no `/dev/null`, `check` of a right program gives 0 today and then (row F).
    - One is refused: today's start returns, the runtime's opens fail, and it aborts. The start does not run today.
  - `poll` fails for good: the runtime asks `fcntl` of 0, 1 and 2. If that kills, the start does not run today. If one is refused, the start returns, having changed nothing, and the runtime does what it does today. If none is, each answer is true. Lowest first, the start opens for each closed one. The lower numbers were open, or are filled by then, and a new descriptor gets the lowest free number. So each open lands on the number it is meant for. The runtime makes the same opens on the same numbers today, with the same calls and arguments. They succeed, or the start would not run today. The runtime then finds none closed and opens nothing. What `main` finds is what it finds today.
  - `epoll_create1`, the line and the `close` of step 5 come only after an open of `/dev/null` has failed. There either today's start makes them too, as in the second case above, or the command ends by a signal today.

  The same argument shows where it ends: it needs true answers, and it needs the second call to meet what the first one met.
- **What is left needs a false answer, or a fault that treats two equal calls differently.** A start that acts on what it has seen cannot know that the runtime will see something else. The three traps in it are cases 1, 2 and 3 above. In each, an earlier design, or the first prototype of this one, did more than the runtime would: it closed, judged, filled or ended where today's command goes on.
- **The price is in the pinned text**: 59 lines of code more before the runtime's start, where no lint of the standard library's contracts applies. They hold no `unsafe`.

**What would change it:** a start that works today and ends otherwise under a lasting refusal, or in a way that "What gets worse" does not have; a runtime that asks something other than `F_GETFD` after a failed `poll`, or fills by another rule, which the tests of rows B3 to B5 would show; or the owner's word that v0.1 keeps today's ends, which postpones it and does not refute it.

## Safety and failure behavior
### What gets worse
Named here because requirement 1 has exceptions, and because the owner is told.

**What they have in common.** The start makes calls that the runtime then makes again. Under a call that is refused for good, no start that works today ends otherwise. Each item below needs something else: 2 and 8 a false answer, and the others, 3 apart, a fault that meets one of two equal calls and spares the other, because it counts them or because it lasts only for a moment. "The search" under "Validation" says how the cases were looked for, and the table after the items goes through the calls one by one. Where an item names no other source, its numbers are the search's, for the release build, out of 108 starts: 27 states with four command lines.

**One failure that comes once and goes.** It depends on the limit on open files:
- **At a limit of three or more, and at none**, `poll` does not fail by itself. There a call that fails one single time, with nothing else wrong, changes no start that works today (the search, without a limit: each fault by itself, before `main` alone, from `main` on alone, or at the Nth call; by the reviewer's runs also at limits of 3 to 9). (Corrected on 2027-01-01: none of these starts had `build`. Eleven such failures, without a limit and at limits of 3 to 9, in the 27 states with ten command lines, five of them `build`: 20,760 of these starts work today, the failure reached 16,229 of them, and none ends otherwise, release build.)
- **At a limit below three** `poll` fails by itself. There one fault that comes once is enough: a refusal or a kill of `fcntl` (item 1), or a kill of the start's `openat` of `/dev/null` or of its `dup` (item 6). A false answer that comes once is enough as well, and this record promises nothing under one. By the reviewer's runs, `EBADF` at the fourth, fifth or sixth `fcntl` takes all 152 starts a build that work today there from 2 to 134, those with all three descriptors usable among them. A closed descriptor that is called open at one of the first three gives the same kinds of ends as a refusal there.

Items 4 to 7 and 9 need such a failure and a second fault beside it. For item 6 a limit below three is that second fault too. Where the `openat` is refused, no end changes there: in a start that works today every number below the limit is in use once the closed ones are filled, so the command can open nothing, whatever fills them. Where the call is killed, ends do change. By the reviewer's runs, 152 starts a build work today in 27 states, at limits of 0 to 2 and with the four command lines; 56 of them are killed with the `openat`, and 8 with the `dup`. With `/dev/null` refused to the start none of the 152 differs, and with the placeholder refused as well 28 give another message and the same status 2. 8 needs a false answer.
1. **A tool that acts on `fcntl` by its count, after a failed `poll`.** The start now asks `fcntl` three times before the runtime asks its three. A tool that fails or kills the Nth call then hits another one than today. It takes a `poll` that fails as well, which it does by itself at a limit below three: there the tool alone is enough. A seccomp filter cannot count (W4); a tracer can. This is issue #98's kind, and it is not carried by any answer the owner has given. Measured with `strace`, in 4,192 rows that work today: 484 differ, 242 in each build. That set has two command lines, `check` of a right program and `--help`. Other command lines are in the second table (corrected on 2027-01-01: this did not say so).

   | After `poll` failing with `EINVAL` | Rows a build | Today | Then |
   | --- | --- | --- | --- |
   | `fcntl` refused at the first, second or third call, no `/dev/null` | 24 | 0 or 2 | 134 |
   | `fcntl` killed at the fourth, fifth or sixth call | 210 | 0 or 2 | 137 |
   | `fcntl` refused at one call, `/dev/null` in place | 8 | 2 | 0 (`--help`) |

   **With `/dev/null` in place, other command lines change too** (corrected on 2027-01-01, after a question from the author of the tests). This record named only `--help` here, and gave a wrong cause: that the command's own call of `fcntl` moves in the count. That call was not touched in the set above, whose tracer followed the first thread alone. The cause is this. Today the refusal meets the runtime's question, and the runtime leaves that closed descriptor closed, or another one that `/dev/null` then does not reach. Then it meets the start's question, the start opens nothing, and the runtime, answered truly, puts `/dev/null` there. So a command line that uses this descriptor finds `/dev/null` where it found nothing. The search had shown it for `check /dev/stdin`, and this record left it out. Run again on the built executables, with nine command lines, every thread's calls counted, `poll` failing with `EINVAL` and no limit on open files; the numbers are the same in both builds:

   | `fcntl` refused at one call, `/dev/null` in place | Starts a build | Today | Then |
   | --- | --- | --- | --- |
   | the first or second; standard output is left closed today: `--help` | 8 | 2 | 0 |
   | the same: `check /dev/fd/1` | 8 | 2, "No such file or directory" | 1, `missing-main` |
   | the same: `build` with `-o` a link to `/proc/self/fd/1` | 8 | **0**, with the program in place of the link | **2**, "it is a device, not a regular file", and the link is kept |
   | the first; standard input is left closed today: `check /dev/stdin`, and `build` of it | 4 and 4 | 2, "No such file or directory" | 1, `missing-main` |
   | the fourth, which is `--help`'s own call today and the runtime's then | 18 | 2 | 0 |
   | the seventh, which is no call today and `--help`'s own then | 18 | 0 | 2 |

   The third row is the only one of the first four in which a start that gives 0 today gives 2. Today's 0 there is the departure that issue #141 is about: with standard output closed, `build` takes its own temporary file for it. `check` of a right and of a wrong program, and `build` with a plain output path, do not change. Nor does any of the nine where the third call is refused.

   It also goes the other way for `--help` where `poll` fails once only: refused at the fourth call, it gives 2 where it gave 0 (the search, 18 starts; corrected on 2027-01-01: this had the seventh call here too, which the table above has now). Among the 210 are starts with all three descriptors usable, which departs from section 6.3's table of statuses, and starts with standard error alone unusable, which departs from C13. Among the 24, the third call refused in `uuc` gives 134 where `uuu` gives 0, a departure from C13.

   **At a limit below three, with `/dev/null` in place and nothing else wrong**, `fcntl` refused at its first, second or third call changes other ends. vertex-review found and counted them; the author's sets did not join a fault by count with such a limit.

   | Closed, limit, `fcntl` refused at its first call | Command | Today | Then |
   | --- | --- | --- | --- |
   | 0 and 1, a limit of 2 | `check` of a right program | 0 | 2 |
   | 0 and 1, a limit of 2 | `check` of a wrong program | 1 | 2 |
   | 0 and 1, a limit of 1 | `check` of a right program | 2, with its message | 134 |
   | 0 and 2, a limit of 2 | `check` of a right program | 2 | 134 |

   Today the refusal meets the runtime's question, and the runtime leaves that descriptor closed. Then it meets the start's question, and the start opens nothing. The runtime gets a true answer and fills that descriptor, and one number is missing. By the reviewer's count, at limits of 0 to 2, 628 of 972 starts a build work today, and 220 of these differ: 172 go from 2 to 134, 20 from 0 to 2, 20 from 1 to 2, and 8 give another message. A kill at the fourth, fifth or sixth call needs no other fault there either: by the reviewer's runs it alone ends every start that works today under such a tool, 114, 152 and 152 a build.
2. **A false answer that lasts.** Three kinds were run: `fcntl` says of an open descriptor that it is closed (`EBADF`); `fcntl` says of a closed one that it is open; `dup` says that it made a duplicate and did not. This record gives no promise under any of them, and no further kinds were looked for. (Corrected on 2027-01-01: one more was, a `poll` that reports one fixed set for good. No start that works today ends otherwise under it: "Validation", "The second search".) The author knows of no policy that gives one. A seccomp filter can, since the error that it returns may be 0 or `EBADF`. The start fills a number, the runtime asks again, gets the false answer again and opens once more. Where few files may be open, that one is missing. It takes a `poll` that fails as well, which it does by itself at a limit below 3. The numbers count starts of the release build in a grid made for this record, at limits of 0 to 9 open files and at none, and not how often it happens ("Validation", "The second search"):

   | The false answer | Work today | End otherwise | **0 to 134** | 1 or 2 to 134 | 0 or 1 to 2 | 2 to 0 or 1 | Killed | Another output only |
   | --- | --- | --- | --- | --- | --- | --- | --- | --- |
   | `fcntl` calls an open one closed | 91,105 | 11,908 | 2,316 | 6,766 | 2,607 | 0 | 172 | 47 |
   | `fcntl` calls a closed one open | 80,397 | 322 | 12 | 168 | 84 | 49 | 0 | 9 |
   | both, for different descriptors | 39,234 | 3,755 | 300 | 2,352 | 1,073 | 0 | 0 | 30 |
   | `dup` reports a duplicate that it did not make | 30,880 | 364 | 2 | 188 | 77 | 85 | 0 | 12 |

   - **Where the end becomes 134, a message is often lost**: in the first row, 2,309 of the 6,766 had printed one today.
   - **Nine is the highest limit that was run, and no bound.** At nine, 648 starts of the first row still end otherwise, and 7 and 12 of the second and the last.
   - **Without a limit on open files** 47 starts of the release build still end otherwise. No start of the release build goes to 134 in these runs; three of the debug build do, where `fcntl` answers falsely in both ways at once. 28 starts are killed. Like the other killed ones of the first row, they meet a policy that also kills a `dup` of one number: the start duplicates another number than the runtime did. And where standard output stays closed today because of the false answer, it gets `/dev/null`: 19 starts give 0 or 1 in place of 2.
   - In most of these starts the command runs out of open files. There section 6.3 leaves the status open but for 0 and 1, and C13 does not compare the two runs (C12 and C13 as ADR-0016's V1 amends them). For a user it is worse all the same.
   - The false `EBADF` itself is issue #120, open.
3. **One end by a signal becomes another.** Where today gives 134, the end is 159:
   - with `fcntl` refused, under a filter that also kills a `close`, or with `poll` failing under one (2,000 rows). In 864 of them the filter names 0, 1 or 2, and ends the start's own new `close`. In the others it kills every `close`, or that of 3, and the command gets further than today until one comes;
   - with `fcntl` refused, `poll` failing, or a limit below 3, under a filter that also kills `epoll_create1` (836 rows). Killed there by SIGKILL, as `strace` can do it, the end is 137 (180 rows);
   - under a policy that kills `fcntl` for one or two of the three descriptors, where today's command ends with 134 before it makes such a call (corrected on 2027-01-02: this was missing, and so were the two ends in rows B7 and E′). In the second search these are 7,290 starts a build, 600 of them without a limit on open files. All their faults last, no answer is false, and none of them works today. In 7,080 the start now asks about a descriptor that today neither the start nor the runtime comes to: one below it is refused, or `poll` fails and the open for a closed one below it fails. In 210 the start fills what it must, and `--help` then makes the call itself. They were run with a tracer that kills by SIGKILL, and under a filter the end is 159. The other way round, 36 starts a build go from a kill to 134, by a fault of a moment: `poll` fails for the start alone, every `dup` is killed, and the limit is three.

   And where a tool kills `fcntl` by its count after a failed `poll`, as in 1, a start that gives 134 today gives 137 (324 rows).
4. **`poll` fails once and then answers, under a policy that kills a process for `fcntl`.** Today the start returns, the runtime's `poll` answers, and a release `check` runs without `fcntl`. Then the start asks `fcntl` after its failed `poll` and is killed: 159. That is so with all three descriptors usable too, which departs from section 6.3's table of statuses. No tool that counts `fcntl` is needed, but one that fails a single `poll`. Run with `strace` and a seccomp filter: of 108 starts of the release build 81 work today, and all 81 end with 159. In a debug build none of the 108 works today, because the standard library asks `fcntl` there itself.

   **Not taken: a second `poll` by the start before it asks `fcntl`.** It would end this where `poll` fails exactly once and leave it where it fails twice, and it would move the count of `poll` in every start in which `poll` fails, one more case of issue #98.
5. **`poll` is interrupted once (`EINTR`).** Today the start returns there. Then it asks again and goes on, so that with a descriptor closed or open only as a path step 3's `openat`, `dup` and `close` are new in that start. What issue #98 says of these calls without an interruption then holds with one. (Corrected on 2027-01-01: this named only a killed `close` and a refused third `poll`. In the 27 states with ten command lines, five of them `build`, 270 starts for each fault, release build: where the second `openat` of `/dev/null` is refused, 260 starts that work today end with 134, and one descriptor closed or open only as a path is enough. Where the second `dup` is killed, 120 that work today are killed, each with two or three such descriptors. Where `close` is refused and few files may be open, some starts end with 134 at limits of 4 to 8, and some with 2 in place of 0 or 1 at limits of 6 to 11; none differs at 3, or at 12, the highest limit run. Nothing was open above 2 in these starts. The owner's answers of 2026-12-21 on issue #98 were about starts without an interruption. They cover none of these ends, which are still asked about.) Run with `strace` and a filter that kills one `close`: for `close(0)`, the 36 starts with 0 closed, of 108 that work today, end with 159, as they do today without the interruption; for `close(3)`, all 76 that work today. The count of `poll` moves by one as well: if the third is refused with `EPERM`, every start ends with 134, also with all three usable.
6. **`/dev/null` is refused to the start, and opens a moment later for the runtime.** Today the runtime then puts `/dev/null` on the closed descriptor. Then the start has already put its placeholder there. This is so where `fcntl` is refused (row E1, 18 starts), where `poll` has failed (row B5, 18, and no policy on `fcntl` is needed) and where `poll` was interrupted once (30). A path that names the descriptor gives 2 where it gave 0 or 1, and `--help` with standard output so gives 2 where it gave 0. Where the placeholder is refused too, every command line gives 2. Where a policy kills `epoll_create1`, or the `close` of row E1, or where the moment's fault kills the start's `openat` or `dup` and does not refuse it, the command is killed. Where `poll` and `fcntl` both answer, today's start does all this already (row F). The case of row E1 was run with `strace` and a seccomp filter too: 9 starts went from 1 to 2, and 3 gave another message. The search's 18 are 9 from 1 to 2 and 9 from 0 to 2.
7. **`poll` answers the start and then fails for the runtime, with `fcntl` refused and no `/dev/null`.** Today the runtime learns nothing and leaves each descriptor as it is, and the command runs. Then row E1 has closed the one open only as a path and filled it. A path that names it gives 2 where it gave 0 (9 starts); 3 more give 2 as before, with another message. At a limit of 3 or 5 it happens with `/dev/null` in place. (Corrected on 2027-01-01: the start fills a closed descriptor as well, and these starts had no `build`. With `-o` a link to a closed standard output, `build` gives 0 today and replaces the link. Then it gives 2 and keeps the link, as in item 1: all 9 starts with standard output closed, release build. And the limits are 3, 4 and 5: 82, 17 and 3 of 270 starts differ there, and none at 0 to 2 or at 6 to 9, with nothing open above 2. At 3, command lines that name no descriptor are among them: `check` of a right program gives 2 where it gave 0 in 12 of the 27 states, since the number that was filled is then missing for the source.)
8. **False answers that need no low limit.** (Corrected on 2027-01-01: this said "without a low limit". The second of these happens at low limits too, with one fault fewer.)
   - `fcntl` calls an open descriptor closed, `poll` fails for the start alone, and there is no `/dev/null`: 2 where it was 0 or 1, and 134 in a debug build, with all three usable.
   - `poll` calls an open descriptor closed for the start alone, `/dev/null` is refused to the start, and `fcntl` is refused: **the start closes an open descriptor and puts its placeholder there.** What the command writes there is lost: `check` of a wrong program ends with 1, as before, and its message is gone. What it reads or prints there fails: `check /dev/stdin` of a right program and `--help` give 2 where they gave 0. Today the start returns. At a limit of three open files `/dev/null` is refused by itself, so there two faults are enough; the status is 2 with today's command as well, and the message is lost. (Corrected on 2027-01-01: limits of four and five belong here too, as vertex-review found. The limit itself refuses `/dev/null` where fewer numbers are free below it than `poll` reports descriptors. With all three usable and nothing open above 2, `poll` must call one of them closed at a limit of three, two at four, and all three at five. At four and five the status can change as well: `check /dev/fd/0` of a right program gives 2 where it gave 0. From six on, and without a limit, `/dev/null` has to be refused by something else. These numbers are the result of a grid with nothing open above 2. What decides is how many numbers below the limit are free at the start, and each descriptor that the command inherits there takes one. Run as a control, with all three called closed: 3 to 5 with nothing more open, 3 to 6 with 3 open, and 3 to 7 with 3 and 4 open, 504 starts for each, release build. ChatGPT and the specification guardian had each found this by reading.) (Corrected on 2027-01-01, one more end: where `poll` names a descriptor and leaves out a lower one that is closed in truth, the placeholder lands on the lower one, and the start ends the command itself, with 2, whatever the command line, `check` of a right program included: 420 of 1,890 starts, of which 303 give 0 or 1 today and the other 117 give 2 today as well. Its line, "the placeholder landed on another number", is seen in 30 of them. In the others descriptor 2 is unusable or is itself called closed. This is a false answer of its own, and no usable descriptor need be called closed for it: in 24 of the 42 pairs of state and answer that end so, none is.) In the safety argument below, the case that is not covered is the open descriptor which the start closes (corrected on 2027-01-01: this said "this is the case").

9. **`poll` fails once, and an `openat` is refused by its count.** One descriptor is closed and another open only as a path. Today the runtime opens `/dev/null` once and duplicates it. Then the start opens for the closed one, and the runtime, whose `poll` answers, opens for the other. If the second `openat` of `/dev/null` is refused, that ends the command with 134 (48 starts). And the command's own opens come one later: if the fourth open is refused, it is then the source's, and the end is 2 where it was 0 or 1 (36 starts; 78 where `poll` was interrupted). (Corrected on 2027-01-01: where `poll` is interrupted, one descriptor closed or open only as a path is enough, for either refusal. And `build` makes one more open, of its output. If the fifth open is refused, it gives 2 where it gave 0: 21 of 270 starts after a failed `poll` and 51 of 270 after an interrupted one, release build. None differs where the sixth or the seventh is refused.)

**Every call of the start, against a fault that meets it and spares the runtime's.** "Runs" is an end by the command line's own status.

| The start's call | Made where today's start makes none | The fault | Today | Then | Item |
| --- | --- | --- | --- | --- | --- |
| `poll`, the first | no | `EINVAL`, `ENOMEM`, `EAGAIN` | returns; the runtime's answers; runs | goes on with step 7, whose calls are new here; runs, but for what follows | 4, 6, 8 |
| | | `EINTR` | the same | asks again and goes on with step 2 | 5, 6 |
| | | another error | the same | the same | |
| | | killed | killed | killed | |
| | | calls an open one closed, or leaves out a closed one and names a higher one (corrected on 2027-01-01: the second was not named) | runs | runs; but not with `/dev/null` and `fcntl` refused as well | 8 |
| `poll`, again | after `EINTR` | any | runs | as for the first; killed if it is | 5 |
| `openat` of `/dev/null`, step 3 | after `EINTR` | refused | placeholder where `fcntl` answers; else runs with `/dev/null` | placeholder in both | 6 |
| | | killed | killed; after `EINTR` runs | killed | 5, 6 |
| `dup`, step 3 | after `EINTR` | refused | opens `/dev/null` again; runs | the same | |
| | | killed | killed; after `EINTR` runs | killed | 5, 6 |
| `close`, step 3 | after `EINTR` | refused | what it opened stays open; runs, but for a low limit; after `EINTR` runs | as today without `EINTR`: where few files may be open, 134 or 2 in some starts (corrected on 2027-01-01: this named 134 at a limit of 5 alone) | 5 |
| | | killed | killed; after `EINTR` runs | killed | 5 |
| `fcntl(F_GETFL)`, step 4 | after `EINTR` | refused | returns; runs if `/dev/null` opens for the runtime, else 134 | fills | 6 |
| | | killed | killed; after `EINTR` runs if `/dev/null` opens for the runtime | killed | 6 |
| | | calls an open path closed | 2, or 134 in a debug build | the same | |
| `close` of a reported number, step 5 | where `fcntl` is refused, and after `EINTR` | refused or killed | never made there | 2, or killed | 3, 6 |
| `epoll_create1`, step 5 | the same | refused or killed | never made there | 2, or killed | 3, 6 |
| `fcntl(F_GETFD)`, step 7 | always | refused | never made; the runtime's answers | the start opens nothing and the runtime fills; runs, or 134 without `/dev/null`, as today; a refusal by its count: item 1 (corrected on 2027-01-01: this said "at a limit below three" only) | 1 |
| | | killed | runs | killed | 1, 4 |
| | | calls an open one closed | runs | runs with more `/dev/null` open; 2 where `/dev/null` is refused too, and the ends of item 2 at a low limit | 2, 8 |
| | | calls a closed one open | runs | what is meant for a higher one lands on it, and the runtime opens once more; runs, but for a low limit | 2 |
| `openat` or `dup`, step 7 | always, in place of the runtime's | refused | never made; the runtime's `/dev/null` opens | a refused `dup` opens again; a refused `openat` gives the placeholder | 6 |
| | | killed | runs | killed | 6 |
| `epoll_create1`, step 7 | always | refused or killed | never made | 2, or killed | 3, 6 |
| two `rt_sigaction`, `write`, `exit_group`, step 6 | where the start ends and today's returned | any | never made | the start ends the process; the runtime repeats none of them | |

**The reverse: a fault that spares the start's call and meets the runtime's.** On `poll`, item 7 and issue #98's third case. On `openat`, "The race" below, issue #98's second case and item 9. On `fcntl`, item 1. After a failed `poll` a fault on the runtime's `openat` or `dup` alone no longer matters for a closed descriptor, since the start has filled it.

### What stays
- **Issue #95**: a policy that refuses `poll` with another error, such as `EPERM`, ends every start with 134.
- **A policy that kills a call** ends the command with 159: `poll`, `fcntl` and `epoll_create1` where the table says so, and an `open` with `O_CLOEXEC` in the runtime (W4, line 949).
- **Issue #98's cases** (W4, "Its property"; "What B2R's start adds"): the `close` of step 3, the second `openat`, the second `dup` and the second `poll`. One more of that kind stays as it is today: `poll` fails with `EINVAL` the first time only, a descriptor is open only as a path, and there is no `/dev/null`. The start leaves the path, as the runtime would after the same error. But the runtime's `poll` answers, reports the path, and the open that follows fails: 134 (76 rows).
- **The race**: `/dev/null` opens for the start and, a moment later, not for the runtime, for one because the system's table of open files has filled (ADR-0016, requirement 4). Of the two forms of it without a race, row E at a full table is gone, and row B at a full table is left only as row B3′, the next item: there the runtime's open meets the full table without a race. That is by reading, and was not run. (Corrected on 2027-01-01: it has been run since, with the full table imitated by injection, and ends with 134 with today's command and with the new one.)
- **`fcntl` refused for one or two of the three descriptors, where `poll` fails** (issue #69; row B3′). A closed one for which `fcntl` is not refused is left to the runtime, and where its open fails the end is 134, as today. Each of the two other ways that were built fills most of them, and each has a price that is higher ("Alternatives", step 7). Where `fcntl` is refused for all three, none is called closed, and the command runs. What the end departs from is as today: from C13 with standard error alone unusable, unless running out of open files is the cause (V1); with 0 or 1 closed it is ADR-0011's open question.
  - At a limit of 0, 1 or 2 open files, with `/dev/null` in place: 450, 290 and 120 starts a build with `fcntl` refused for one, of the 26,730 under "The three ways". Refused for two: 270, 120 and 40, of 35,640 in a further set ("The second search"). Without `/dev/null`, that set has 1,350 and 810 more at these limits.
  - At any limit, where `poll` is made to fail and `/dev/null` cannot be opened: in the same set 1,800 starts with `fcntl` refused for one and 1,080 with it refused for two, of 3,240 each, at limits of 3 to 9 and at none.
- **The same, where `fcntl` is refused at one call only**, with `/dev/null` absent: 134 in 180 rows, as today.
- **`close` refused, at a limit of 3 to 8 open files**: as today, 134 in 210 starts a build of the 26,730, and in 456 rows of the older runs at limits of 3 and 4. They are two groups. The reviewer ran the 210 with the command before W4 as well (`c3c769c`, linked as `cargo build` linked it then, and statically):
  - **135, at limits of 4 to 8**, 60 of them with no descriptor closed and one or more open only as a path. That command ended with a status there: 2 in 131, 0 in 3 and 1 in 1. W4's start brought the crash. This is issue #98's kind, and v0.1 carries it by the owner's decision of 2026-12-11 (ADR-0012, line 1090). It is so of a policy that begins after the dynamic loader, or where there is none. Under one that begins with the first instruction, the loader ended that command with 127.
  - **75, at limits of 3 and 4, by row E**, with at least one descriptor closed and at least one open only as a path; in 45 of them the third is unusable too (corrected on 2027-01-01: this said "with one descriptor closed and another open only as a path", which is so of the other 30). That command ended with 134 there too, and without any policy. It is issue #79's crash, which W4 ended and which a refused `close` brings back. The owner directed that issue #79 be fixed before release, and has not been asked about this rest of it.
- **`dup` answers falsely where `poll` answers.** Step 3 closes each duplicate again, by the number that `dup` gave. If `dup` made none and names an open descriptor, the start closes that one. Today's start does this, and this record leaves it. With 1 and 2 closed and `dup` answering 0, `check /dev/stdin` of a right program ends with 1, today and then, where it ends with 0 without the false answer. Like the other false answers it goes to issue #120.
- **A failed `poll` with `fcntl` refused** leaves a closed descriptor closed, and the command runs so, as today (case 1). When the source is opened, section 6.3 allows that: the descriptor "is still as it was". (Corrected on 2027-01-01: **that does not hold where `close` is refused too.** The C library opens the list of the process's own memory, `/proc/self/maps`, at every start. Here it cannot close it again, and the list stays on the lowest free number, which is the descriptor left closed. A command line that names that descriptor then reads the list as its source: `check` or `build` of `/dev/stdin`, or `check /dev/fd/1`, reports some 90 errors in it and ends with 1. It is so today and after this change. Three things are needed: a `poll` that fails, by a policy or by itself at a limit of two open files; `fcntl` refused for a closed descriptor, for that one alone is enough; and `close` refused, for the number that stays closed alone is enough. Where `poll` is made to fail, no limit on open files is needed. The descriptor that stays closed is the one for which `fcntl` is refused. Only with `/dev/null` in place and 0 and 1 closed can it be 1 with `fcntl` refused for 0, because `/dev/null` then lands on 0. Run under real seccomp filters with today's command and the new one, debug and release: 216 of 19,440 starts with `/dev/null` and 192 of 19,440 without it, the same starts with all four. They count only starts whose standard error can be read. This is issue #152.) **In `build` it is a departure, today's and then still there.** The temporary file is open while the output path is looked at, and it has the lowest free number. Where only one descriptor is closed, it is that one, and W2 allows no regular file of the compiler's own on it. Traced, with today's command and with this text: with `-o` a link to the closed descriptor 1, `build` finds its own temporary file there, puts the executable in place of the link and ends with 0.

### The safety argument, where it changes
W4's argument (ADR-0012, lines 929 to 945) stands but for this. Nothing here adds an `unsafe`: there are nine, in the module `linux`, with the same seven foreign functions, one structure and one `global_asm!`.
- **`poll`.** The call stands in a loop. Each time round it gets the same local array of three entries, which is alive across every call. `poll` overwrites only their `revents`, and the start reads those only after a call that returned other than `-1`. On `-1` it reads `errno` and nothing of the array. `EINTR` leads round again, and everything else out of the loop.
- **`fcntl`.** One call, with `F_GETFL` or `F_GETFD`. Neither takes a third argument (`fcntl(2)`: "F_GETFD (void)", "F_GETFL (void)"). It is given 0, 1 or 2, whether open or not, reads the descriptor's flags and touches no memory.
- **`close`, in `Made`'s `Drop`.** It is now also called on a descriptor that `poll` reported and for which `fcntl` was refused.
  - If that number is open only as a path, W4's argument for closing a path holds word for word: it can be neither read nor written, no Rust object owns it, and the placeholder takes its number at once or the process ends.
  - If it is closed, the call fails with `EBADF` and changes nothing. One thread runs, so no other code can have opened that number in between ("What is assumed").
  - It is made once. After an error it is not repeated: on Linux the number is free after `EINTR` too, and a second `close` could meet another file.
  - Where `poll` answers truly, it is never called on a descriptor that is usable, because `poll` does not report one.
  - **W4 had a second guard here, and this record gives it up where `fcntl` is refused.** W4's start closed one of 0, 1 and 2 only where `fcntl` "showed" it "open only as a path" (ADR-0012, line 936). So a false answer of `poll` alone made it close nothing that was usable. This start closes the number on the word of `poll` alone, where `fcntl` gives none. If `poll` is false there and `/dev/null` is refused, it closes an open file that the caller gave, and puts its placeholder on the number. What the command then writes there is lost, and what it reads there fails ("What gets worse", 8). That takes a false answer and two refusals, or one refusal where fewer numbers below the limit are free than `poll` reports descriptors: with nothing open above 2, at a limit of three to five, and at higher ones where the command inherits more (corrected on 2027-01-01: this said a limit of three alone). Where `fcntl` answers, the guard stands: flags without `O_PATH` make the start return (row E).
  - A `dup` that answers falsely where `poll` answers is not covered either: step 3 then closes the number that `dup` named, as today ("What stays").
- **What is assumed.** From the start's `poll` to its return nothing else opens or closes a descriptor. That is so in an ordinary start: the C library calls the entries of `.init_array` one after the other, before `main`, in the one thread there is, and after `execve` no signal has a handler. A library loaded before the command could break it by starting a thread or setting a handler in a constructor of its own. What such a constructor has opened or closed before the start runs is harmless, since the start asks what is there. The official executable is linked statically and loads no library.
- **What is kept.** After a failed `poll` each `/dev/null` is given up by `std::mem::forget` on its `Made`, which is safe, so its `Drop` does not run and it stays open until the process ends, as the runtime leaves its own. Before the runtime's start nothing owns 0, 1 or 2, and the standard library's streams then find an open file there, as they do after the runtime's own open.
- **The standard library before the runtime's start.** `io::stderr()` writes the finished line by `write_all`, in one piece. `writeln!` now writes to a slice in memory. The rest is as W4 has it.
- **Allocation.** The line takes none. `io::Error::other` still allocates, on the path that ends the process because a placeholder landed on another number.
- **Panics.** The new code indexes an array of length three by a constant, slices a buffer by a length that the slice itself gives, and does one subtraction that cannot pass zero, since what is left of the buffer is never more than the buffer. That none can happen is argued, as in W4.
- **What it leaves.** Where step 7 fills, one open `/dev/null` or one epoll descriptor for each closed descriptor, on that number unless `fcntl` or `dup` answered falsely.
- **Constants.** Five more, by the `libc` crate's values (0.2.191 in the local registry, read for this record): `F_GETFD` 1, `EINTR` 4, `EAGAIN` 11, `ENOMEM` 12, `EINVAL` 22. The crate then writes fourteen by hand.

## Compatibility and migration
- **For a user:** in the cases of the table, a command that works, or status 2 with a reason, in place of a crash; but in row B3′ the crash stays. In an ordinary start nothing changes, and no added code runs.
- **The checksum of the official executable changes.** The conformance run and the release candidate are made again by their usual commands.
- **Issue #96** can be closed by the coordinator once the change has merged and been verified. **Issue #79 stays open** for a refused `close` at a limit of 3 or 4, until the owner has answered for it. **Issue #69 stays open** for a policy that refuses `fcntl` for one or two of the three descriptors where `poll` fails ("What stays"). What else "What stays" lists goes to the issue that covers it. Of "What gets worse", 1, 4 to 7 and 9 go to issue #98, 3 to issue #69 (corrected on 2027-01-02: item 3 had no issue here), and 2 and 8 to issue #120, with what "What stays" says of a `dup` that answers falsely; none is waived.
- **x86-64 Linux only**, as the module is.

## Implementation dependencies
**When the implementing step may merge.** Not before the owner has said whether v0.1 takes this change ("Owner decision", question 1). **If the owner's answer is that v0.1 does not take this change, the implementing step does not merge before v0.1 is released.** Once it is on `main`, a v0.1 built from `main` has the change in it, and to build v0.1 from an earlier commit would answer the owner's question as well.

**What the implementing step must bring**, in a pull request of its own after this one is accepted, tests first:
1. **The text**: `lib.rs` with the SHA-256 above, `pinned.rs` with it, and the counts on their new lines.
2. **The tests**, each seen to fail on today's command unless it holds what must not change: that the start asks `fcntl` nothing where `poll` reports none, and nothing where `/dev/null` opens; rows B1, B3, B3′, B4 to B6, E1 and G; cases 1 to 4 and 7; the start that decided step 7 ("Alternatives": 0 and 1 closed, a limit of 2, `fcntl` refused for 0); the same start with `fcntl` refused at its first call only, by its end, which is 2 where today gives 0 ("What gets worse", 1); `poll` failing once only; the limits of 0, 1 and 2; the line in one `write`, and what follows a short `write`; and that after a failed `poll` with nothing closed the start makes no call but `poll` and `fcntl(F_GETFD)`. The 25 tests that exist name this record by its first number, ADR-0019, in their comments; that is brought up to date.
3. **All of W4's evidence again on that head** (ADR-0012, "The evidence the implementing step must bring"): E66's matrix, debug and release; E1 and E25; the limits, the end cases, the start in secure-execution mode and the timing; E67, as root and with a preloaded library; both streams byte for byte, with the harness shown to report a planted difference; and the reproduction scripts `VTX-026-repro-*.sh`, whose expected lines change for F1 and F4 where today's end is 134. With them the runs of this record: `close` killed and refused, the faults by count, the two faults at once, and both searches. `build` is added to the command lines of the second search and of "The three ways", with its output compared as well. (Corrected on 2027-01-02: this now says what came of the two searches. The first, and the second's set of 594,000 starts with `check` and `--help`, were made again on that step's executables, debug and release, and give this record's figures. The step's handoff says who made them, on which files, and what was not run.)
4. **`docs/handoffs/evidence/VTX-034-enfile-rowe.sh` run again**: its modes `table+fcntl` and `table+poll` then give 2. Its header's expectations are of the older command.
5. **The entry**: the starts in secure-execution mode of ADR-0017's "Validation", on the new executable.
6. `orchestration/checks.sh` and CI.
7. **The mutation check** that `GOVERNANCE.md` asks for code, with every survivor argued.
8. **The sentences** of "What the records then read", and the comment in `tools/cli/src/report.rs` (row 51), which changes no code there. ADR-0015 gets the four notes of rows 45 to 48 and nothing else.
9. **If v0.1 takes the change**: a new conformance run and a new release candidate, by their own tasks, since the official executable is another file.

## Validation
**What was run on this text**, on 2026-12-31 and 2027-01-01, by the author of the text: Linux 7.0.0-56 on x86-64, rustc 1.100.1, the release recipe's flags, debug and release, each run under `orchestration/capped`. The programs: today's, release SHA-256 `40118329…`, the release candidate's, and debug `1147f41e…`; and the pinned text's, release `ec26ce28…` and debug `93c0a3e9…`. The expected ends were written before each run and compared by a script. The rows, scripts and expectations are in the evidence folder, `VTX-036/questions/fix-2c/v5/` and, for the searches, `v4/`, which is not in the repository. Status and both streams were compared whole.

Each row of the table is a set of starts that were made twice, once with today's command and once with this text. "Differ" counts those that do not end with 134 today and then have another status or another output. Debug and release are added together. In eight of the debug matrix's ten environments today's half is from the first run of the same program file, earlier on 2026-12-31. Where today's command was run a second time, every row came out the same. What became of the starts that end with 134 today is in the handoff (`docs/handoffs/VTX-049-start-records.md`).

| Set | Starts | Work today | Differ |
| --- | --- | --- | --- |
| E66's matrix, release: `/dev/null` in place and absent | 18,360 | 14,140 | 0 |
| E66's matrix, debug: all ten environments | 104,760 | 75,680 | 0 |
| What the matrix lacks: `poll` failing with `EAGAIN` or `ENOMEM`, limits of 0 and 2 | 8,640 | 5,420 | 0 |
| `close` killed or refused, alone and with `fcntl` refused, `poll` failing or a limit of 2, 3 or 4 | 42,336 | 30,792 | 0 |
| A call changed by its count, in most rows together with a failing `poll` (`strace`) | 6,264 | 4,192 | **484** |
| Two faults at once, and `EINTR` (`strace`) | 2,592 | 1,662 | 0 |
| `epoll_create1` killed, with `fcntl` refused, `poll` failing or a low limit (seccomp) | 1,944 | 1,108 | 0 |
| E1, E25, the end cases and the starts in secure-execution mode | 5,612 | 5,612 | 0 |

- **The 484** are those of "What gets worse", 1. The starts with a false answer that lasts are under 2 there and not in this table.
- **Where a start ended with 134 and now ends with 0, 1 or 2**, its end was compared as well. With `fcntl` refused it is today's end of the same start without the filter, but for `--help`, whose printing needs `fcntl` itself. At a limit of 1 or 2 it is status 2, with a message where standard error is usable. That the start's own line is one `write` is held by a test.
- **Those that stay 134** in the two sets with `strace` are the cases under "What stays" and those with a false `EBADF`: 92 starts of the debug build, 38 of them in today's row G, and two of the release build (case 2).

- **The corrections to what was expected** are kept beside the expectations. The one that matters: in a debug build, case 2 above without `/dev/null` stays 134 in every state, where 2 was expected for all but one.
- **The tests of the second author.** Another Claude session derived the ends from W4, this change's description and the code of `6e41ce0`, without opening the change, and wrote 12 tests. From this record's steps and table, and still without opening the text, it wrote 13 more, mostly of the calls that the start makes and their order (`feat/VTX-049-start-recovers`, `start_recovers.rs` and `start_calls.rs` at `e858021`). On this text all 25 pass, debug and release. On today's debug command 18 fail, by that session's runs; the other seven hold what must not change. Five starts that ask `fcntl` too often, too early or the wrong thing were made from this record's first text, and the tests notice each. What the tests do not reach yet is that step 7 opens nothing where one answer is refused, and a `poll` that fails once ("Implementation dependencies", 2). They found one thing that this record had left out: the standard library's line in case 2. In the whole workspace, with all 25, the counts' lines and the pinned copy brought up to date, 812 tests pass, three are ignored, as they are today, and one fails, the test of the old row B.
- **The three ways** to do step 7 ("Alternatives"), on the same starts. Each call that the start makes was refused for good, `fcntl` also for one descriptor alone, each with `poll` as it is and failing, at limits of 0 to 9 open files and at none, in the 27 states and with five command lines, `check` of a right and of a wrong program, `check /dev/stdin`, `check /dev/fd/1` and `--help`: 26,730 starts a build. Debug and release give the same numbers.

  | | Work today | of them end otherwise | End with 134 today | of them end by a status then | stay 134 |
  | --- | --- | --- | --- | --- | --- |
  | Fill each closed one, whatever `fcntl` says of the others | 22,160 | **176** | 4,570 | 4,360 | 210 |
  | Give back what lands elsewhere | 22,160 | 0 | 4,570 | 4,350 | 220 |
  | Open nothing where one answer is refused: **this text** | 22,160 | **0** | 4,570 | 3,500 | 1,070 |

  Of the 176, 100 go from 2 to 134, 27 from 1 to 2, 15 from 0 to 2, 28 from 2 to 0 or 1, and 6 give another message. Of the 1,070, 860 are the refusals of `fcntl` for one descriptor and 210 those of `close`.

  **What these figures count.** They are starts in a grid that was made up for this question, each run once. They do not say how often anything happens. They cover refusals that last and limits, and no kills, no false answers and no failure that passes. And a part is counted twice: at limits of 0 to 2 `poll` fails by itself, so there the 3,645 starts with `poll` made to fail repeat the others, with the same ends. Without them 20,090 starts work today and none ends otherwise; 2,995 end with 134, 2,355 of these then by a status, and 640 stay, 430 for `fcntl` and 210 for `close`.

  Under a `dup` that answers falsely, 112 starts that work today end otherwise only where something is given back.
- **The search** for starts that work today and then end otherwise, made after a specification guardian's report had named three that an earlier text of this record lacked. A tracer written for it (`v4/all/fault-f.c`) makes each of the six calls `poll`, `openat`, `dup`, `close`, `fcntl` and `epoll_create1` fail, kills the process there, or gives a false answer (`poll` and `fcntl`): at each call, only before `main` and so for the start alone, only from `main` on, or at the Nth call. Each in the 27 states and with four command lines, debug and release:
  - every combination of up to three out of 36 faults that last or come before or after `main`, limits of 3 and 5 open files among them: 474,444 starts a build;
  - every one of 69 faults by count, each pair of them, and each with nine that last: 321,732 starts a build.

  | | Release | Debug |
  | --- | --- | --- |
  | Starts that work today, both sets | 440,259 | 388,222 |
  | of them under one fault alone or none (108 under none), in the first set | 3,313, none differs | 3,043, none differs |
  | under lasting faults alone or none (the same 108) | 35,093, of which 80 differ, all in item 2 | 29,076, of which 59 differ, all in item 2 |

  In the second set, too, no fault alone changes a start that works. Nine more starts a build in the first, with `close` refused and standard input closed, gave another output by chance: there `check /dev/stdin` reads the process's own memory map, with today's command too, and its addresses differ at each start. The search was made on the record's first text, and again on this one: but for that chance, no start ends in another way. Every other start that differs needs two faults or more, and its smallest sets of faults are those of "What gets worse", 1, 2 and 4 to 9. The causes had been written down before the runs. Items 7 and 9 had not been foreseen. The guardian's three cases were run with `strace` and seccomp filters as well. The counts of items 4 and 5 agree; item 6 says where its numbers differ. What the search does not show: a fault by count, or one that meets only the start or only the runtime, at a limit below three, where `poll` fails by itself (its limits are 3 and 5, and in the second set there is none; "What gets worse", under "One failure that comes once and goes" and in items 1 and 6, has what the reviewer found there); more than three faults at once, errors other than the one or two tried for each call, and calls that are merely slow.
- **The second search**, made after the guardian's and the reviewer's second readings had each found a start that ended otherwise under a refusal for one descriptor. Its tracer (`v4/one/fault-d.c`) can treat a call for one descriptor otherwise than for another, as a seccomp filter can. All its faults last. At limits of 0 to 9 open files and at none, in the 27 states:
  - `fcntl` for 0, for 1 and for 2, each answered truly, refused, killed or answered falsely in either way, with `poll` as it is or failing, and with `/dev/null` or without: 594,000 starts;
  - `close` or `dup`, for every number or for one of 0 to 4, refused or killed; `epoll_create1` refused or killed; `poll` reporting for good one fixed set, each of the eight, of which one is the truth in each state (corrected on 2027-01-01: this said "any wrong set"); each with `fcntl` as it is, refused for all or for one, and false: 522,720 starts, release build only;
  - `dup` that answers falsely, and `check /dev/fd/1` as a fifth command line: 45,738 starts;
  - `fcntl` refused for one or for two of the three, with `poll` as it is or failing, and with `/dev/null` or without, and five command lines: 35,640 starts a build. 23,565 work today, debug and release, and none of them ends otherwise. 12,075 end with 134 today: 5,745 of these then end by a status, and **6,330 stay**, all in row B3′. This set is the less favourable one, since it holds nothing but such refusals. Without its own repeats at limits of 0 to 2 it is 5,745 of 10,350, and 4,605 stay.

  The command lines of the first two sets are `check` of a right and of a wrong program, `check /dev/stdin` and `--help`; the last two have `check /dev/fd/1` as well. None has `build`.

  In the release build 605,984 of the first three sets work today. 285,497 of those have no false answer, **and none of these ends otherwise**. Nor does any of the 78,871 in which `poll` reports a fixed set for good, a wrong one in 70,154 of them. The other three kinds of false answer are in item 2. All starts that differ were made again with both programs, and gave the same ends. 76 starts read their own memory map, as above.

  *Corrected on 2027-01-01.* This said 637,905 and 110,792. In the 152,064 starts with a fixed set from `poll`, the false answer had reached the command only in part: the number that `poll` returns did, and the flags that say which descriptor is meant did not. The tracer was compiled without `-fno-strict-aliasing`, which the first search's tracer had been given for this same fault, and so GCC dropped the store of the answer. vertex-verification-engineer, a Claude session, found it. It made these 152,064 starts again with both release programs, and its rows take the place of the old ones. Its tracer first has to pass a control, which shows for each kind of fault that it arrives. Item 2 and the 285,497 have no start of this kind in them, and item 8 comes from the first search.
- **An ordinary build links nothing new**: 83 undefined dynamic symbols in the debug build and 82 in the release build, the same names as today.

**Not established by this record:**
- Timing, E67, the reproduction scripts, `checks.sh` and CI on this text.
- Another machine, kernel or C library.
- A system's table of open files that is really full. It was imitated.
- `build` in either search and in "The three ways". Their command lines are `check` and `--help`. `build` is in E66's matrix, in the sets beside it and in the set with `close`, and was traced in the case that "What stays" names last. (Corrected on 2027-01-01: after the acceptance VTX-049's implementing step ran the second search and "The three ways" with `build`, debug and release, but the second search's set with a fixed `poll` in release alone; its handoff has the results. Items 4 to 9 and the failures that come once were run with five `build` command lines, release build only. The first search still has no `build`.)
- E66's matrix under a `poll` that answers falsely. The searches have that fault, by a tracer and with four command lines only, and the second search in the release build only (corrected on 2027-01-01: this did not name the build).

## Conformance tests
None new. `tests/conformance/` starts the compiler with `/dev/null` as standard input, and with no policy on its calls. The command's own tests hold this change, in `tools/cli/tests/` ("Implementation dependencies", 2).

## Open questions
None that this record needs answered. Issues #95, #98 and #120 are other questions on the same starts, and are not decided here. Whether v0.1 takes this change is under "Owner decision".

## Owner decision
**Asked of the owner: two questions, each alone.** The record is accepted without an answer to either. The code is not merged without an answer to the first.

1. **Does v0.1 take this change?**
   - If yes: the implementing step merges when its reviews and runs are done. The official command is then another file, so the conformance run and the release candidate are made again.
   - If no: the implementing step does not merge before v0.1 is released. What is left of issues #69 and #79 stays in v0.1.
   - Point 7 below, on a condition of ADR-0015, belongs to this question.
2. **Does v0.1 wait for this change?** This arises only if the first answer is yes.
   - If yes: v0.1 is not released before the change is in it.
   - If no: v0.1 does not have to wait if the change is not ready then. What is left of both issues is then in that release.

No answer to these two questions allows a release with anything under "What gets worse" or "What stays". For the 135 starts with a refused `close`, the owner's decision of 2026-12-11 does. (Corrected on 2027-01-01. What that decision covers is read here from ADR-0012. The reading is the project's, made by the coordinator on that day, and not the owner's words. It covers the `close` of a descriptor that the start itself opened, in step 3, where a policy refuses it at a limit on open files and also where one kills it, **and only in starts that the command without W4's fix ran**: "where the command without the fix gives 0 or 2" (ADR-0012, "What remains", line 1036) and "where today's runs" (the same record, "Consequences and risks", the entry that begins "**W4 adds one `poll` to every start**", line 1090). So it does not cover the 75 starts of row E with a refused `close`: that command crashed there too, and nobody has asked the owner about them. And it covers nothing new: the `close` calls that this record adds, under "What gets worse", 3 and 5, are still asked about.) The rest is asked separately, before a release, by VTX-011's list.

**The owner's answers**, as the coordinator reports them: both given on 2027-01-01, in the coordinator's session, each to its question alone.
- To question 1: "Yes" (pull request #149, comment 8294479732).
- To question 2: "Yes" (pull request #149, comment 8294834242).

The owner's earlier word stands beside both: v0.1 is not released with the defect of issue #69, and issue #79 is "fixed before release" (ADR-0012, lines 5 and 41). With the change too, what "What stays" names of both issues stays. Only the owner can allow v0.1 to be released with either.

**Not asked again: the question on `fcntl`.** On 2026-12-11 the owner was asked whether three `fcntl` calls on every start are acceptable, and did not decide it. W4 withdrew the question, because its start "is killed in no row where today's runs" (ADR-0012, line 960; line 48 says it in other words). "What gets worse", 4, ends that premise: after one failed `poll`, a policy that kills `fcntl` ends a start that runs today. The question is not put as one that holds this record. The calls are made only after a failed `poll` or a refused `/dev/null`, and in an ordinary start there are none. It stands by name in what the owner is told, and the owner may decide otherwise.

**What the owner is told at acceptance** (the corrections in points 2, 6 and 9, marked with their day, were made after it and were not part of that report; the owner is told of them separately):

**How to read the numbers.** We made up a grid of starts and ran each one: streams open or closed, a few command lines, limits, refused calls. The numbers count these starts. They do not say how often something happens on a real machine. Some starts are in the grid twice, because one check fails by itself where at most two files may be open, and we made it fail there as well.

1. **What it is about.** Some sandboxes, and very low limits on open files, make `vertex` crash without a message when standard input, output or error is closed and the system's empty file `/dev/null` cannot be opened. The program uses two calls to ask whether a stream is open, `poll` and `fcntl`. Nearly always the crash comes where one of them fails or is refused.
2. **What gets worse.** A sandbox that always refuses a call breaks nothing that works today. We compared 26,730 starts of the grid, most of them under such a sandbox or a low limit on open files. 22,160 work today, and none of these changed. `build` was not in this grid. It was in other sets of ours, and there no start that works changed under such a sandbox or limit either. Four other things get worse. Each was seen only with a tool, or a sandbox made for the test, that interferes with the program. We know of no real one that does.
   - **An interference that hits one of two equal calls and spares the other**, because it counts calls or lasts only a moment. Today the program makes some calls once, and then it makes them twice. Such a tool can crash it, or end it with status 2, where it runs today, in some cases with everything open. This goes to the other cases of issue #98.
   - **A sandbox that answers falsely**: it says that an open file is closed, that a closed one is open, or that a copy was made that was not. It can then crash, or end with status 2, where today it works or ends with a message. Nearly all such starts also had a low limit on open files. We ran limits up to nine, and it still happens at nine. In a few it happens with no limit. We promise nothing under such answers. The wrong answers themselves are issue #120.
   - **Two or three faults at once, one of them a wrong answer, can make it close a stream that is open.** Then what it writes there is lost, and its status stays right only where nothing was to be read or printed there: a source on standard input can no longer be read, and `--help` can end with 2. (Corrected on 2027-01-01, so you were not told this at acceptance: there is one more case. The wrong answer leaves out a stream that is closed and names a higher one, and `fcntl` and `/dev/null` are refused. Then every command ends with 2, `check` of a right program too, mostly without a message.)
   - **One bad end becomes another.** In some starts that crash today, the program gets one step further, and the sandbox then kills it.

   This record does not accept any of them for you; they are written down with their numbers.
   **One case by name, since you were once asked about it:** a sandbox that kills a program for the call `fcntl`. In an ordinary start `check` never makes that call, today or after this change. As it starts, the program looks at the three streams twice (`poll`): first in our own code, then in Rust's.
   - Today it makes the call `fcntl` in two cases. Either the first look has found a stream that is closed or cannot be used, and `/dev/null` cannot be opened. Or the second look fails with one of three errors. In both, such a sandbox ends the program, today and after this change.
   - After this change there is a third case: the first look fails with one of these errors. If only the first look fails, the program can work today. After this change such a sandbox ends it.

   We do not hold the change for it. You may decide otherwise.
3. **What gets better.** In the same grid 4,570 starts crash today. 3,500 of them then work, or end as they would have for another reason, or stop with status 2 and one line that says why, if there is somewhere to write it. The other 1,070 still crash, and point 6 says which. Without the starts that are in the grid twice, 2,995 crash today and 640 still do. **A second grid shows less.** It holds only the sandboxes that we do not help fully. There 12,075 starts crash today, and 6,330 still do.
4. **What it does not touch.** An ordinary start is the same, step for step. No rule of the language changes.
5. **What it changes in the guarded file.** One file may hold code that Rust cannot check for memory safety, and a test compares it with an agreed text. This agrees on a new text. It has no more of that code than before. Its ordinary part grows by 59 lines.
6. **What stays.**
   - 860 of the 1,070 in the first grid, and all 6,330 in the second: a sandbox refuses `fcntl` for some of the three streams and not for all. In the first grid it refuses it for one stream, and the program may have at most two open files. In the second it refuses it for one or two. There it also happens without such a low limit, where the sandbox makes `poll` fail too and `/dev/null` cannot be opened. This is a part of issue #69. Two ways to help here were built. One broke starts that work today. The other adds one more place where a wrong answer makes the program close a stream that is open. Point 2 and the next point have the others. So we left these starts as they are.
   - A sandbox that says a copy was made that was not can already make the program close an open stream as it starts. This change leaves that as it is.
   - The other 210 of the first grid: a sandbox refuses to let files be closed. This change does not touch them. They are two groups:
     - **135, which you have decided.** The program may have four to eight files open. Before our earlier repair it ended there with a status, and the repair brought the crash. On 2026-12-11 you decided that v0.1 carries this (issue #98).
     - **75, which nobody has asked you about.** The program may have three or four files open, one stream is closed, and another is open in a way that cannot be used. (Corrected on 2027-01-01, so you were not told this at acceptance: in 45 of the 75 the third stream cannot be used either.) The program crashed there before the earlier repair too. This is the crash of issue #79, which you directed to be fixed before release. The repair does not reach it where files cannot be closed.
   - A sandbox that refuses `poll` with "not permitted" still crashes every start (issue #95). What a sandbox kills stays killed. And where a sandbox makes both `poll` and `fcntl` fail, `build` can still take its own unfinished file for the output that it was told to write to (issue #141).
7. **A condition of an earlier decision of yours.** On 2026-12-22 you chose how the v0.1 program is built (issue #78, option A). One of its conditions says that the start that we change here "stays as it is". We read it as a condition on that piece of work. That work kept it, and is done. This change alters the start from now on. The reading is ours. If you meant the condition to hold for good, tell us, and this change does not go ahead as it is. With the code, the record that you chose from (ADR-0015) gets four dated notes that say what has changed since. Your answers, and the option as you chose it, keep their words.
8. **What was run, and what was not.** The numbers are under "Validation". One machine and one kernel. The agent that wrote the change also wrote the runs. Another Claude agent worked out what each start must end with from a description, without having seen the code, and wrote tests that agree. A third one, the reviewer, ran most of the first grid again and reports the same counts. All of them are Claude agents, so none of this is an independent review.
9. **What stays yours.** Two questions, each alone: does v0.1 take this change, and does v0.1 wait for it?
   - You decided that v0.1 is not released with the crash of issue #69, and directed that issue #79 be fixed before release. This change removes a part of what is left of each. What it leaves is in point 6: the 860 and the 6,330 for issue #69, and the 75 for issue #79.
   - If v0.1 takes the change, the program is a new file. The conformance run and the release candidate must then be made again.
   - If v0.1 does not take it, the crashes that it would remove stay in v0.1, and the code is not merged before v0.1 is released.
   - If v0.1 takes it and waits for it, there is no v0.1 without the change. If it takes it and does not wait, and the change is late, the crashes that it would remove are in v0.1.
   - None of these answers allows a release with anything under points 2 and 6, except the 135, which you have decided already. (Corrected on 2027-01-01, so you were not told this at acceptance. It is how the project reads that decision of yours. The reading is the coordinator's, and these are not your words. Your decision is on one moment. As it starts, the program opens `/dev/null` itself to try it, and closes it again. You decided on a sandbox that refuses this close where only a few files may be open, or that kills the program for it, and only for starts that ended with a status, and did not crash, before our earlier repair. The 75 of point 6 are not among them: they crashed before that repair too, and you are still asked about them. With this change the program closes something in more starts than before. A sandbox that kills it there is under point 2, and you are still asked about that as well.) Before a release you are asked about everything else there, each by itself.
   - The code is not merged before you have answered the first question.
   - You can also overrule the record. Before the second pull request merges, that undoes the short notes in four older records. After it, the file, its copy, the tests and the later notes in older records go back, and the crashes are back.

## Follow-up
- **Whatever the owner answers**, and before VTX-011's list is put to the owner, the coordinator writes into it the four cases that it lacks ("What the records then read"): the 75 starts with a refused `close` under question 2, issue #141, the 76 starts where `poll` fails the first time only and a descriptor is open only as a path, and the starts that read the process's own memory list as their source, issue #152 (corrected on 2027-01-01: the last two were not named here). This is owed with a yes and with a no.
- The coordinator puts "What gets worse", 1, 4 to 7 and 9, on issue #98, and 2 and 8, with the `dup` of "What stays", on issue #120 when this merges, and tells the owner of them by name.
- The departure in `build` ("What stays", the last) goes to issue #141.
- VTX-011's list for the release gate and the limitation statements that go with v0.1 follow whichever of the two commands is released. For the new one its questions change as "What the records then read" says; only question 4 falls away.

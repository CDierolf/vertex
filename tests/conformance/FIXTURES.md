# The conformance fixtures

Each fixture is one small program or one command line, with its whole expected result beside it.
The expected results come from `docs/specification/language-v0.1.md` and `docs/specification/grammar.ebnf` alone, worked out by hand; `why` in each file says how.
Where the specification leaves something open, a fixture asserts nothing about it, and says so under `open` where a reader could expect it to.
The runner has a few rules of its own that ask for more. They are listed as such, under "Rules of the runner's own".

A run of them is conformance evidence only on the official executable, which `orchestration/release-build.sh` builds (ADR-0015, option A), and with all of them.

The conformance fixtures are in `fixtures/`, in directories named after the section of the specification that they test.
`two-errors/` beside it holds a set of its own, which is run and is not conformance: see "One error in each, and the fixtures with two" below.

## Running them
```bash
orchestration/capped orchestration/release-build.sh
orchestration/capped python3 -I tests/conformance/run.py target/x86_64-unknown-linux-gnu/release/vertex
```

The runner runs the fixtures against the executable it is given, and builds none. Its first line has the SHA-256 of that executable. Its last three lines are:

- `conformance fixtures: `, with how many of them ran, passed, failed and were skipped, and how many further runs of trapping programs were made. It also says what the executable is, by the recipe's own check of its linkage and its entry (`orchestration/release-build.sh --check`);
- `two errors, never counted as conformance: `, with the same four numbers for that set, which are in no other count;
- `result: `, for the run, with how each set ended, and the SHA-256 again when all of it passed.

When fixtures failed, one line before these, `failed: `, names all of them, of both sets; and when some were skipped, one line `skipped: ` names those. What was wrong with each stands further up, where it ran.

**Conformance is passed on the official executable and on no other.** The status is 0, and the last line says `result: PASSED`, only if every fixture of both sets ran and passed, the recipe's check called the file the official one, and the fixtures are those beside the runner.
On any other executable, such as a `cargo build` during development, the same fixtures run, and each failure is reported just the same. When all of them pass, the run says `NOT CONFORMANCE`, with what the recipe found, and its status is 4. The same holds when the recipe could not be run or did not answer plainly, and when `--fixtures` or `--two-errors` names another directory.
`run.py` has the other statuses. An executable that changes during the run is refused, with status 2.

**How many fixtures there are** stands in `counts.txt`, and nowhere else. When one of the repository's two sets has more or fewer, the run is refused with both numbers and status 2, and no fixture runs. So whoever adds or removes a fixture changes that file with it, and one that is lost, or that lies in the other set, is noticed.

The runner cannot tell from which revision the executable was built, nor whether a fixture was changed: a report names the revision of both.

## Testing the runner
```bash
orchestration/capped python3 -I tests/conformance/test_runner.py
orchestration/capped python3 -I tests/conformance/test_official.py OFFICIAL ORDINARY
```

The first tests the runner with the stand-ins of `stand_in.py` in place of a compiler and of the recipe. With `SHOW=1` in the environment it prints what the runner said each time. It also runs the tests of `test_wrong_passes.py`, where only one thing is wrong each time, and those of `test_parts.py`, which give the runner's parts their input directly.
The second tests that it tells the official executable from others that pass the same fixtures: an ordinary build, and the official one stripped or entered elsewhere.

## The two kinds of fixture
**A program**: `NAME.expect`, with its source in `NAME.vtx` beside it. The runner checks, builds, rebuilds and runs it.

**A command line**: `NAME.case`, which makes some files, runs `vertex` once with the arguments it lists, and compares the status, what was written and the whole directory afterwards.

Both are lines of `key: value` in UTF-8, one value to a line, with nothing else in the file.
In the values of `generate`, `make`, `argument`, `path` and `after`, `\xHH` stands for one byte (two hexadecimal digits), and `\n`, `\r` and `\t` for a line feed, a carriage return and a tab.
Every other backslash stands for itself, so `\u{1b}` and `\x{e2}` are the text a diagnostic shows.

### Keys of both kinds
| Key | Meaning |
| --- | --- |
| `section` | the sections of the specification that the fixture tests, the main one first |
| `why` | how the expected result follows from the specification |
| `open` | what the specification leaves open here, and the fixture does not assert |
| `needs` | what the runner needs to run it: `an ordinary user` (not root), `/dev/full`, or `/proc/sys/kernel/ostype` (a file of the kernel that reports the size 0 and contains `Linux` and a line feed). Without it the fixture is skipped, counted and named |
| `compiler` | the exit status of `vertex` (section 6.3) |
| `compiler-stdout` | `empty` (section 6.2: `check`, `build` and a usage error write nothing there); `usage`, for `--help` and `-h`; or `/dev/full`, which connects it to that device and compares nothing |
| `error` | with status 1: `LINE:COLUMN KIND` of the first header line on standard error |
| `program` | the exit status of the built program (section 5.3) |
| `program-stdout`, `program-stderr` | `empty`, or `line TEXT`: exactly that text and one line feed |

### Keys of a program (`.expect`)
| Key | Meaning |
| --- | --- |
| `source` | the source is this file, from the root of the repository, and not `NAME.vtx` |
| `generate` | the source is not a file but these pieces, in order: `COUNT x TEXT` is the text that many times |
| `length` | the number of bytes of the source, which the runner compares first |
| `bytes` | the source in hexadecimal, for a source with bytes that a reader or an editor may not show; the runner compares it first. `none` is an empty file |
| `errors` | `2` for a source that holds two errors on purpose: every fixture of `two-errors/`, and none of `fixtures/` |
| `output` | `executable`: `build` leaves an executable at the output path and changes nothing else; `none`: it leaves the directory as it was |

### Keys of a command line (`.case`)
| Key | Meaning |
| --- | --- |
| `make` | one entry of the directory the command runs in, in order: `file NAME TEXT`, `append NAME COUNT x TEXT` (adds that text that many times to a file), `directory NAME`, `symlink NAME TARGET`, `hardlink NAME EXISTING`, `fifo NAME`, `socket NAME`, `mode NAME OCTAL`. A space in a name is written `\x20` |
| `argument` | one argument, in order; nothing after the colon is an empty argument |
| `umask` | the umask of the command, octal; 022 otherwise |
| `path` | with status 1: the path as the header writes it (section 6.2, "Escapes in a diagnostic") |
| `after` | `unchanged`: every entry of the directory is the one it was, with its mode and its content; `executable NAME`: the same, but NAME is now a regular file that is an executable |

## What holds for every fixture
These are checked on each run, and no file repeats them.

- `check` never writes a file, and neither command writes to standard output (sections 6.1 and 6.2).
- With status 1, the first header line on standard error is `PATH:LINE:COLUMN: error[KIND]: ` and a message, with the path, position and kind that the fixture gives. The message, further lines and further diagnostics are not compared (section 6.2, O5).
- With status 0 or 2 there is no header line with a kind of the table of section 6.2: a source that passes has no diagnostic, and a usage or I/O error is not one (sections 6.1 to 6.3). With status 0, `check` and `build` write no warning: "v0.1 has no warnings (S6)" (section 4.5). The runner lets them write no other line either, by a rule of its own.
- `check` and `build` write the same diagnostics for the same rejected source (section 6.1, O7).
- Standard error holds no character of the table of section 6.2 but the backslash and the line feed (rule 2 and C5). This is asked of every status, and beside the usage too.
- A byte of a path or an argument that is not UTF-8 is escaped (rule 1 and C5). With status 1 the runner compares the path of the first header line, and asks nothing of any other byte: rule 2 is the only one for a message and a further line. With status 0 or 2 it looks for the bytes of the arguments anywhere on standard error, and for no other byte.
- A line feed in a quoted path or argument is escaped (rule 2 and C5: "so that each is one line"). The specification does not say how many lines a message with status 2 has, so the runner does not count them. It takes a line feed for the argument's where the text before it ends as the argument does before its own line feed, back to the argument's previous line feed or its beginning, and the text after it begins as the argument goes on, up to its next line feed or its end. On both sides the characters of the table, whether raw or escaped, the backslash, bytes that are not UTF-8 and U+FFFD are left out first. See "What a pass does not show".
- `build` with status 1 or 2 leaves the directory as it was, without a temporary file (section 6.1, O2). The removal of the temporary file is best effort in the specification; nothing in these directories makes it fail.
- A built program writes nothing but the message of a trap (sections 5.1 and 5.2) and makes no file.
- A program that ends by a trap is run twice more: with standard error closed, and with standard error a pipe whose reading end was closed before the program started. Both runs exit with 70, and nothing is written to standard output or to the directory (section 5.2; ADR-0005, "Validation"). The runner takes a fixture for a trapping one when `program` is 70 and `program-stderr` is one of the two messages of section 5.2, so a `main` that returns 70 is not one. Every program starts with SIGPIPE at its default and no signal blocked, so that only the trap's own mask can keep the broken pipe from killing it.

### Rules of the runner's own
These ask for more than the specification says. A compiler that fails one of them and nothing else has not been shown to break the specification.

- **Nothing on standard error from `check` and `build` with status 0.** S6 excludes warnings, and the runner cannot tell a warning from another line, so it takes none. Whether another line may be there the specification does not decide (issue #127). `--help` and `-h` are not asked: "No fixture asserts that `--help` or `-h` writes nothing to standard error" (ADR-0010, "Follow-up").
- **The whole of standard error is the same from `check` and `build`** for a rejected source, and not the diagnostics alone. The runner cannot tell the further lines of a diagnostic from other lines, which section 6.2 (C5) does not forbid. ADR-0006, "Validation", asks for the same standard error in one test; the runner asks it of every rejected source.
- **A line in the form of a header, with a kind of the table, is a diagnostic.** With status 0 or 2 the runner refuses it, and with status 1 it takes the first of them for the first header line. The specification leaves the form of the other lines free (C5), and does not say that none of them may look like a header. With another word in place of the kind, as in `vertex:1:1: error[usage]: `, the runner does not take a line for one.
- **A byte of an argument that is not UTF-8 stands nowhere on standard error** as it is, with status 0 or 2. Where the argument is quoted, rule 1 and C5 ask for that. The runner cannot tell a quotation from the compiler's own words, for which there is rule 2 alone, so it refuses the byte in both. In the same way, and with every status, it takes a line feed for an argument's wherever the argument's text stands on both sides of it.
- **A `build` with status 0 changes nothing but the output.** The specification says that `check`, `--help`, `-h`, a usage error and a `build` of a rejected source make no file, and that a `build` that fails later removes its temporary file. Whether a `build` that succeeds may make another file it does not say.
- **The directory keeps its mode**, whatever ran in it. The specification speaks of files only. After a step that changed it the runner puts it back, so each step answers for itself.
- **The owner's execute bit.** The specification says "executable, subject to the process umask"; whether that means all three execute bits is not settled (ADR-0010, C15).
- **The owner's read bit.** The runner looks into the output and compares it with that of the second build, so it refuses one that its owner may not read. The specification asks only that it is executable.
- **A process has 60 seconds, and may write 64 MiB** to each stream. The specification sets no time (section 6.3, line 420), and no number of diagnostics (ADR-0010, C6).

Two things that the runner asks of a rejected source beyond its first header line are not among these: that both commands write the same diagnostics, and that no character of the table stands in a message or a further line. Section 6.2 says (line 394) that "tests assert only the path, position and kind of the first header line". That keeps the fixtures off what is left free, "never the message text, so wording can change freely" (ADR-0006, "Consequences and risks"). It does not bar what the records make normative: "the two commands therefore write the same diagnostics" (ADR-0006, O7), and of a message, "How it is escaped is part of the contract" (ADR-0006, "Amendment: escapes").

Two checks come from `README.md` and the board and not from the language's specification:

- the ELF file of each program built, whose form `docs/architecture/compiler.md` describes;
- two builds of the same source with the same command line, byte for byte the same. The second is made after the first output is taken away, and all that this page asks of the first build is asked of it too: the status, both streams, the directory, and that the output is a regular file with the owner's read and execute bits and no bit that the umask takes away. Its program is not looked into or run again, since it has the bytes of the first. An output that is not a regular file is not opened.

## One error in each, and the fixtures with two
Section 6.2 of the specification says (line 394): "Each negative conformance fixture contains exactly one error". Every rejected source under `fixtures/` does.

It also says (line 383): "The compiler must report the first error in source order within the first phase that fails; it may report more". No source with one error can show whether a compiler does that.
The fixtures in `two-errors/` test this sentence. Each holds two errors and is marked `errors: 2`, and its form is that of every other program.

Because of line 394 they are not conformance fixtures. They are run each time and counted apart, and **a conformance claim never rests on them**: not on their number, and not on their having passed.
The runner keeps the two sets apart. It refuses a fixture marked `errors: 2` under `fixtures/`, and one without that mark under `two-errors/`.

## The required list
What `README.md` requires, and where it is.

| Required | Fixtures |
| --- | --- |
| factorial -> 120 | `5.1-evaluation/factorial`, on `examples/factorial.vtx` |
| precedence 2 + 3 * 4 -> 14 | `3-syntax/product-before-sum`, `parentheses-group`, `binary-operators-are-left-associative`, `precedence-of-the-binary-operators`, `unary-operators` |
| signed arithmetic | `5.1-evaluation/signed-arithmetic`, `comparisons` |
| loops with mutable locals | `5.1-evaluation/loop-with-mutable-locals`, `loop-that-runs-zero-times`, `return-out-of-a-loop`, `nested-loops`, `quotient-and-remainder-agree` |
| branches | `5.1-evaluation/branches`, `3-syntax/else-if-chain`, `4.3-definite-return/both-branches`, `return-nested-in-every-branch` |
| nested function calls | `5.1-evaluation/nested-calls`, `calls-inside-long-argument-lists`, `recursion-in-an-argument` |
| recursive calls | `5.1-evaluation/recursion-in-two-places`, `recursion-between-two-functions`, `locals-survive-a-recursive-call` |
| more than six parameters | `5.1-evaluation/seven-parameters`, `twelve-parameters-of-both-types`, `calls-inside-long-argument-lists`, `long-calls-in-a-row`, `eighth-argument-before-the-ninth` |
| Bool short-circuit avoiding a trap | `5.1-evaluation/short-circuit-avoids-a-trap`, `truth-tables`, and `and-`, `or-evaluates-the-right-operand` |
| signed division and remainder | `5.1-evaluation/division-truncates-toward-zero`, `division-of-the-extremes`, `5.2-traps` |
| i64 overflow wrapping | `5.1-evaluation/arithmetic-wraps` |
| negative return, low byte | `5.3-exit/minus-one`, `minus-three-hundred`, `least-value` |
| local shadowing | `4.1-names/shadowing-in-nested-blocks` and the others of that directory |
| invalid token | `2.1-source-text`, `2.2-white-space-and-comments`, `2.3-tokens` |
| missing brace | `3-syntax/missing-closing-brace`, `missing-opening-brace`, and the `end-` fixtures of `3.1-syntax-error-position` |
| unknown name | `4.1-names/unknown-name`, `unknown-callee`, `unknown-assignment-target` |
| duplicate declaration | `4.1-names/duplicate-variable`, `duplicate-parameter`, `duplicate-function`, `variable-with-the-name-of-a-parameter` |
| immutable assignment | `4.2-types/assignment-to-a-plain-variable`, `assignment-to-a-parameter`, `assignment-to-a-function` |
| mismatched types | `4.2-types` |
| wrong arity | `4.2-types/too-few-arguments`, `too-many-arguments`, `arguments-for-no-parameters` |
| absent main | `4.4-entry-point/no-main`, `main-in-another-case`, `empty-file`, `comments-only` |
| wrong main signature | `4.4-entry-point/main-with-a-parameter`, `main-that-returns-a-bool` |
| missing reachable return | `4.3-definite-return` |
| diagnostic span, nonzero exit, no new output | every rejected source |
| ELF checks | every program built |
| deterministic builds | every program built |

## What a pass does not show
A compiler can do any of these and pass, and nothing in the runner's report says so:

- `--help` and `-h` may write anything to standard error beside the usage, so long as its characters are escaped by rule 2 of section 6.2, and no line of it is a header with a kind of the table. That is not a fault: the specification leaves it open (ADR-0010, "Follow-up");
- with status 2, a path or argument that is quoted wrongly in another way: with a character left out or replaced, as `?` or U+FFFD for a byte that is not UTF-8, or with another escape than section 6.2's. A raw line feed is missed where only a part of the argument is quoted; where the argument begins or ends with it; where anything that the comparison does not leave out is put into the argument's text on either side of it, as spaces that indent the next line; and where another character on that line is spelled in a wrong way that the comparison does not leave out, as in `a?[2J` and `b?.vtx` on two lines for `a\x1b[2J\nb\xff.vtx`, or with `\x1b` written out in place of `\u{1b}`. The path of the first diagnostic is compared whole, and the wording of the other lines is the compiler's own;
- a byte that is not UTF-8, as it is, anywhere in what is written for a rejected source but in the path of the first header line; and with status 0 or 2, one that no argument has outside its well-formed characters, as the first byte of an argument's `é` alone. For a message, a further line and the compiler's own words the specification has rule 2 alone, which does not speak of such a byte. A path that another line quotes with status 1 is to be escaped (C5), but the runner cannot tell that line from a message;
- with status 1, a line in the form of a header whose kind the table does not have, beside the diagnostic that is expected;
- an executable that the umask would let others run, and that only its owner may: the runner asks for the owner's execute bit, and for no bit that the umask takes away;
- an output with the set-user-ID, set-group-ID or sticky bit, such as the mode 4755. The specification says "executable, subject to the process umask", and the umask takes none of the three away;
- another owner, group, access time or extended attribute of the directory or of an entry in it, and another modification time of a directory. What is compared of each is what kind of file it is, its device and inode, its mode, the target of a link, and of a regular file the content, the size and the modification time;
- a compiler that reads one byte more than the size the file system reports, and stops there. The file of `source-with-another-size-than-its-length` reports the size 0, and its first byte alone is a syntax error at 1:1 too. One that trusts the size and reads nothing is noticed;
- a file that `vertex`, or a program it built, writes outside the fixture's directory. The runner looks at that directory only;
- a process that `vertex` or a program leaves running after its own end, and what that one does. It is noticed, as a step that takes too long, only if it holds standard output or standard error open past the time limit.

## What is not here
- **Status 3** (section 6.3): no source that the specification allows makes a compiler fail, so no fixture can ask for it.
- **Stack exhaustion** (section 5.4): the specification says that no conformance test depends on it. So a compiler whose calls give back no stack is not noticed here.
- **The position of the error when something too deep follows a call without arguments at depth 128** (section 3.2; issue #123). The call itself is valid: a file is an error when a block or an expression is deeper than 128 (ADR-0008, N3, with the depth that N1 gives), and an empty argument list holds neither. Two fixtures of `3.2-nesting` have one. What is not decided is only where an error after it is reported, since the sentence on that position names the `(` of an argument list and says nothing of an empty one.
- **Closed standard streams of `vertex` itself, limits on files and on open files, and a start in secure-execution mode**: these are tested under VTX-026, VTX-028 and VTX-035. So a trap that does not block SIGXFSZ is not noticed here. None of the fixtures assumes an answer to what is open there.
- **An operating system that answers falsely about a standard descriptor** (section 6.3; issue #120): what the compiler may do then is open. The runner puts no filter on system calls, and no fixture assumes an answer.
- **Encoder unit fixtures against known instruction bytes** (`README.md`): these need the compiler's library and not its command. They are unit tests of the code generator.

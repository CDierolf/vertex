# ADR-0010 — Command behaviour the specification does not decide
Status: Proposed
Date: 2026-12-09 (proposed)
Authors: Claude (Claude Code; implementer agent; task VTX-021)
Reviewers: none yet. The record needs a specification guardian agent's report of what changes for a user and a reviewer agent's approval. Both are same-vendor agent reviews, not independent ones.
Decision authority (owner or delegated agents): the coordinator, under GOVERNANCE.md ("Delegated engineering authority"), by the procedure of `.claude/skills/vertex-rfc/SKILL.md`. The answers that add specification text change what a user of the compiler sees. I read them as the first row of that skill's table, as ADR-0009 was. The answers that add no text are implementation choices, the second row. The specification guardian says which row each answer is in. Answers may be accepted one by one. The owner is told of each accepted answer and may overrule it.
Decision evidence (PR and reviewed SHA): none yet.
Supersedes: none. If accepted, it amends these records without editing them: ADR-0006 O1, O2, O6, O7 and its amendment on escapes; the last sentence of ADR-0009 Z4; and one cell of the table in section 6.2 that O8 refers to. "Amendments" at the end says which answer amends what.

## Question
What does the `vertex` command do in the sixteen cases that the specification does not decide? They were found by VTX-010 and by the review of pull request #39.

## Context
VTX-010 merged `vertex check` and `vertex build` as `c683e7d`. Its handoff, `docs/handoffs/VTX-010-cli.md`, lists where the specification is silent:
- ten proposed decisions under "Decisions (accepted vs proposed)". This record calls them decision 1 to decision 10, in the handoff's order;
- five gaps under "Gaps in the specification". This record calls them gap 1 to gap 5:
  - gap 1: a standard error that cannot be written;
  - gap 2: escapes in the command's other lines;
  - gap 3: the position of an invalid encoding;
  - gap 4: the umask;
  - gap 5: `build` without `-o` on a rejected source.

The reviewer of that change added finding F2: `build -o` replaces an existing output that is not a regular file. It also remarked that `--help` exiting with status 2 is a developer-experience choice that this record should look at again.

VTX-010 implemented the conservative reading of each of the sixteen cases, and its reviewer ruled that each may merge as an implementation choice. This record proposes an answer to each case. For each case it gives what a user sees today and what another compiler does.

**How it was observed.** The command was built in the task's worktree at `3d02aeb`, whose code is the code merged in `c683e7d`. The build was `orchestration/capped cargo build --locked -p vertex-cli` (debug profile, Rust 1.100.1), on Linux 7.0.0-43, x86-64, running as an ordinary user (uid 1000). Every case was run through `orchestration/capped`, from small shell scripts in a scratch directory. The output quoted below is what those runs printed.

The same cases were run on two other compilers on the same host:
- gcc 15.2.0, which links with GNU ld 2.46;
- rustc 1.100.1. A trace shows that it links through `cc -fuse-ld=lld` with its own `rust-lld`.

Go, Zig, Clang and javac are not installed here. What this record says about them comes from memory. It is marked so, and it is not evidence of the same weight.

### The sixteen questions and the answers

| # | Question | From | Answer | Same as VTX-010 | Specification text |
| --- | --- | --- | --- | --- | --- |
| 1 | Other spellings and orders of the command line | decision 1 | C1: none; exactly the two forms | yes | yes |
| 2 | `--help`, `-h`, `--version` | decision 1, the reviewer's remark | C2: `--help` and `-h` give the usage on standard output and status 0; `--version` stays a usage error | no, for `--help` and `-h` | yes |
| 3 | An operand that begins with `-` | decision 2 | C3: never a path, and `-` is not standard input | yes | yes |
| 4 | A usage error and a rejection: which comes first | gap 5 | C4: the command line is judged first, and no source is read | yes | yes |
| 5 | The lines that are not diagnostics | decision 3 | C5: their wording is not normative | yes | yes, with 6 |
| 6 | Escapes in those lines | gap 2 | C5: escaped as a diagnostic is | yes | yes |
| 7 | A cap on the number of diagnostics | decision 4 | C6: 100 headers, then one line with the number left out; the specification is unchanged | no | none |
| 8 | An output path that names no file | decision 5 | C7: status 2 after the phases; O7 already decides it | yes | none |
| 9 | An output path that is the source | decision 6 | C8: refused, status 2 after the phases | no | yes |
| 10 | An existing output that is not a regular file | F2 | C9: refused unless it is a regular file or a symbolic link; status 2 after the phases | no | yes |
| 11 | The temporary file's name | decision 7 | C10: not normative; kept | yes | none |
| 12 | `sync_all` before the rename | decision 8 | C11: kept; 6.3 already needs it | yes | none |
| 13 | A thread that cannot start | decision 9 | C12: unspecified, as running out of memory is; status 3 kept | yes | yes |
| 14 | A standard error that cannot be written | decision 10 | C13: the status is unchanged | yes | yes, with 15 |
| 15 | The same, as a gap | gap 1 | C13 | yes | yes |
| 16 | The position of invalid UTF-8 | gap 3 | C14: the first byte after the longest valid prefix | yes (the lexer, VTX-004) | yes |
| — | The umask | gap 4 | C15: the specification decides it; no new text | yes | none |

The rows with a number make the sixteen questions. The umask row is gap 4. Its reviewer ruled it already decided, and C15 agrees, so it has no number of its own. Gaps 1 and 2 are the same questions as decisions 10 and 3, as the handoff of VTX-010 says. So C13 and C5 each answer two rows.

Four answers differ from what VTX-010 implemented: C2, C6, C8 and C9. None of them changes the command in this task. All four go to one follow-up task, described under "Follow-up". Each answer says what a user would see change.

## Requirements
1. Each case has one outcome where conformance can test it. Where the specification leaves a case open, it says so.
2. The statuses stay the four of section 6.3 for every case the specification decides. Status 1 depends on the source alone.
3. Text from outside the compiler never reaches the terminal unescaped. Section 6.2 already requires this of diagnostics.
4. `build` replaces only what it was asked to replace. That is ADR-0006's requirement that "a failed build never damages a previous good executable", carried to the source file and to files that are not executables at all.
5. A rule can be relaxed later without breaking a command line that works today. This is the direction Z5 takes for the size limit.
6. Each answer can be built with the standard library alone and without `unsafe`, as the compiler must be.

## The answers
Each answer is weighed against the ordered priorities of `PILLARS.md`:
1. security and correctness;
2. performance;
3. developer experience;
4. reliability and maintainability;
5. independence.

The specification text of each answer is quoted exactly, as it would be applied in the commit that accepts the answer. Where a text is placed after the text of another answer that is not accepted, it goes where that other text would have gone.

### C1 — The forms of the command line (question 1)
**Question.** May a v0.1 compiler accept other spellings or orders of the two command lines of section 6.1?

**Today.** These all exit 2. Each writes `vertex: <problem>` and then the two usage lines of 6.1:
- `build -o out ok.vtx`
- `build ok.vtx -oout`
- `build ok.vtx --output out`
- `build ok.vtx -o out -o out2`
- `build ok.vtx -o out extra`
- `check ok.vtx extra`
- `check` alone
- no command, an empty command, or an unknown one (`frob`)

For example, `vertex build -o out ok.vtx` writes ``vertex: `build` takes a source path, then `-o` and an output path``.

**Options.**
- **(a) Exactly the two forms, everything else status 2.** This is implemented.
  - Security: no word can be taken for something it is not.
  - Developer experience: someone who types `-o` first sees the usage and retries.
  - Maintainability: one sentence of specification, and conformance can test the refusals.
- **(b) Accept GNU-style options**: `-o` anywhere, `-oFILE`, `--output`, the last `-o` winning.
  - Developer experience: familiar from cc and rustc.
  - Maintainability: every new spelling needs text and tests.
  - A second implementation would have to choose the same set.
- **(c) Leave it open.** Each implementation chooses its own set, and no conformance test can say what `vertex build -o out a.vtx` does.

**Evidence.** Section 6.1 shows the two forms and nothing else, and it does not say whether another command line is an error. gcc and rustc accept `-o` before the input; that is what option (b) would copy. `docs/architecture/compiler.md` mentions an "optional `--emit-ir`". It is not normative, but it is a sign that options will come.

**Answer: (a).** Accepting a form later breaks nothing that works, but refusing a form later would. That is requirement 5. The cost of (a) is one retry, with the usage in front of the user.

Same as implemented.

**What would change it:** a decision to add options such as `--emit-ir`. That decision would also have to say how options and operands are told apart (see C3).

**Specification text.** This goes in section 6.1, as a new first bullet under the code block, before "`-o` is required for `build`":

> - These two forms are the whole command line: the words in this order, `-o` the only option and only where it is shown, and nothing else. `-o` before the source, `-o` joined to its path as in `-oout`, `--output`, a second `-o` and an extra operand are not of either form (C1).

### C2 — `--help`, `-h` and `--version` (question 2)
**Question.** Should `--help`, `-h` and `--version` stay usage errors with status 2 in v0.1?

**Today.** `vertex --help`, `vertex -h`, `vertex --version` and `vertex help` each exit 2. Standard output is empty, and standard error has three lines:

```text
vertex: unknown command `--help`
usage: vertex build <source> -o <output>
       vertex check <source>
```

`vertex check --help` exits 2 with ``vertex: `--help` is not a path here: write `./--help` for a file whose name begins with `-` ``.

**Options.**
- **(a) All three stay usage errors.** This is implemented.
  - Nothing to specify.
  - The command never writes standard output.
  - Developer experience: a request for help is answered with a failure status, on standard error, so `vertex --help | less` shows nothing.
- **(b) `--help` and `-h` as the only argument: the usage on standard output, status 0. `--version` stays a usage error.**
  - Developer experience: the convention every user brings.
  - Maintainability: one more form, and standard output is used for the first time.
  - Security and correctness: no effect.
  - Performance: no effect.
- **(c) As (b), and `--version` writes a version line, status 0.**
  - The version line needs a version to print. What a version of Vertex is, and when it changes, is a release decision, and releases are the owner's (CLAUDE.md, rule 8; GOVERNANCE.md).
  - The workspace's `0.1.0` in `Cargo.toml` has never been decided as a release number.
  - Printing the language version, "v0.1", identifies no build.
  - Printing the git revision needs a build script that runs `git`, which affects reproducible builds.
- **(d) Also `vertex help` and `--help` after a command word.** More forms for no need that has been shown.

**Evidence.** Observed here:
- `gcc --help` and `gcc --version` exit 0 and write to standard output, 62 lines and 5 lines.
- `rustc --help`, `rustc -h`, `rustc --version` and `rustc -V` exit 0 on standard output. `rustc` with no argument also prints its help and exits 0.
- `gcc` alone exits 1 with "no input files". `gcc -h` exits 1 with "missing argument to '-h'".

From memory, not checked here: the GNU Coding Standards ask every program for `--help` and `--version` on standard output, exiting successfully.

The specification's status 0 means "the source passed the four phases", so status 0 for help needs a line in 6.3.

**Answer: (b).**
- Developer experience is the only priority that tells the options apart, and it favours (b).
- The cost is three sentences and a few tests.
- `--version` waits for the owner's decision on how releases are numbered, because a version line without one would state something nobody has decided.
- `-h` is accepted because nothing else in the command could claim it (C3 reserves every word that begins with `-`).

Different from VTX-010 for `--help` and `-h`. **What a user would see change:** `vertex --help` and `vertex -h` would exit 0 and write the usage to standard output, with no `vertex: unknown command` line. `--version` and `vertex check --help` would stay as they are today. Follow-up: see "Follow-up".

**What would change it:**
- The owner deciding how releases are numbered. `--version` then joins `--help`, with one line on standard output and status 0.
- A decision that the command writes nothing to standard output, ever. Then the question is reopened.

**Specification text.**
- Section 6.1, a new bullet after C1's:

  > - `vertex --help` and `vertex -h`, each as the only argument, write a usage that shows the two forms to standard output and exit with status 0. Its wording is not normative (C2).
- Section 6.3, row 0. The old words "success: the source passed the four phases and, for `build`, the output was written" become:

  > success: the source passed the four phases and, for `build`, the output was written; or `--help` or `-h` was given (section 6.1)

### C3 — Operands that begin with `-` (question 3)
**Question.** Should an operand that begins with `-` be a usage error, a path, or, for `-`, standard input or standard output?

**Today.** These all exit 2 with ``vertex: `<arg>` is not a path here: write `./<arg>` for a file whose name begins with `-` `` and the usage:
- `check -`
- `check --`
- `check -x.vtx`
- `build ok.vtx -o -`
- `build ok.vtx -o -out`
- `build -x.vtx -o out1`

`check ./-x.vtx` exits 0, and `build ok.vtx -o ./-out` exits 0 and writes `-out`. `check /dev/stdin` reads standard input: with `ok.vtx` on standard input it exits 0.

**Options.**
- **(a) Never a path; `-` has no meaning. This is implemented.**
  - Security: a file named `-o` or `--help`, planted where someone runs `vertex check *`, is an error and never an option.
  - Requirement 5: every word that begins with `-` stays free for options, `--help` included (C2).
  - Developer experience: `./-x.vtx` for the rare file that needs it.
- **(b) `-` means standard input as the source, and standard output as the output.**
  - On Linux, the only target, `/dev/stdin` already gives the first.
  - Standard output as the output cannot follow O1 and O2: a stream cannot be renamed over, so the atomic replacement and the guarantee about the output path would not hold.
  - A diagnostic's `<path>` would need a name for standard input.
- **(c) Any operand is a path, since in v0.1 the positions are fixed.**
  - Correct today.
  - When the first option arrives, `vertex check -x.vtx` changes meaning, which breaks requirement 5.
- **(d) Accept `--` to end the options.** It needs (b) or (c) to have something to end, and it adds a form.

**Evidence.** Observed here:
- `gcc -weird.c` is an "unrecognized command-line option" and exits 1. gcc does not accept `--` either (`gcc -- -weird.c` reports `--` itself as unrecognized). `gcc ./-weird.c` works.
- `gcc -x c -` and `rustc -` read standard input.
- `gcc ok.c -o -` creates a file named `-`, so in gcc `-` means standard output only for some outputs.

From memory, not checked here: the POSIX utility syntax guidelines let `-` mean standard input, or standard output when the context makes it clear (guideline 13), and make `--` end the options (guideline 10). Both are "should", not "shall".

**Should the rule be in the specification?** Yes. Without it, `vertex check -x.vtx` is an instance of `vertex check <source>`, since `-x.vtx` is a path. The refusal VTX-010 implemented is then a departure from 6.1, not a reading of it. A second implementation could accept the line, and conformance could not say which one is right. The `./` advice is wording and stays out.

**Answer: (a)**, stated in the specification. Same as implemented.

**What would change it:** a need to compile from a pipe on a system without `/dev/stdin`, which v0.1 does not target. That would give `-` the meaning of standard input as the source only.

**Specification text.** Section 6.1, a new bullet after C2's (after C1's if C2 is not accepted):

> - An operand that begins with `-` is not a path, so a command line with one is of neither form, and `-` does not stand for standard input or standard output. A file whose name begins with `-` is named with a directory part, as in `./-x.vtx` (C3).

### C4 — A usage error comes before everything else (question 4)
**Question.** When a command line is of neither form and names a source that would be rejected, is the status 2 or 1? Should the order "usage error before reading the source" be stated?

**Today.** No source is read, and `vertex check bad.vtx` exits 1. The command line is judged first:
- `vertex build bad.vtx`, without `-o`, exits 2 with the usage.
- `vertex build missing.vtx` also exits 2 with the usage, not with an error about the missing file.
- `vertex build bad.vtx -o -out` exits 2 with C3's line.

**Options.**
- **(a) The command line first: status 2, no source read.** This is implemented.
- **(b) Run the phases when the source can be found, and report the usage error only after they pass.**
  - Correctness: the status of a malformed command line would depend on a file's contents.
  - There is no `build` to compare with `check` when the line is not a `build` line.
  - It needs rules for which malformed lines still name a source.
- **(c) Leave the order open.** Two conforming compilers could then give 1 and 2 for `vertex build bad.vtx`.

**Evidence.** Section 6.1 says "Both commands first run the four phases", which presupposes a command. O7 says that `build` "reports no error about the output path" until the phases pass. Read alone, that sentence seems to forbid C3's refusal of `-o -out` before the phases. It does not, once the specification says that O7 speaks of command lines of the two forms.

Observed here: `gcc --bogus missing.c` reports only the unrecognized option, and `rustc --bogus missing.rs` reports only "Unrecognized option". Neither looks at the input.

**Should it be stated?** Yes. The order decides a status that conformance can test (`vertex build bad.vtx` gives 2). The scope sentence is needed anyway to reconcile C3 with O7.

**Answer: (a)**, stated. Same as implemented.

**What would change it:** an option whose value can only be judged with the source in hand. No such option exists.

**Specification text.** Section 6.1, a new bullet after C3's:

> - Any other command line is a usage error, with status 2 of section 6.3. The compiler judges the command line before anything else and then reads no source and creates no file, so `vertex build bad.vtx`, without `-o`, exits with status 2 whatever `bad.vtx` contains. What this section and section 6.3 say of `check` and `build`, O7 included, is said of command lines of the two forms (C4).

### C5 — The lines that are not diagnostics (questions 5 and 6)
**Question.** Is the form of the command's other lines normative? Should the escapes of section 6.2 be specified for them? The other lines are those for a usage error, an unreadable source, an unwritable output and an internal error.

**Today.** Every line goes to standard error, in these forms:
- a usage error: `vertex: <problem>` and the two usage lines;
- an unreadable source: `vertex: <path>: cannot read the source: <reason>`;
- an unwritable output: `vertex: <path>: cannot write the output: <reason>`;
- an internal error: `vertex: internal error: <text>`.

Paths and quoted arguments are escaped as a header's `<path>`. Reasons and texts are escaped as a `<message>`, so a backslash is kept. Observed:
- `vertex: missing.vtx: cannot read the source: No such file or directory (os error 2)`;
- `vertex: : cannot write the output: the output path names no file`.

The tests of VTX-010 cover line feeds, ESC, U+202E and invalid UTF-8 in paths, and 400 random names.

**Options.**
- **(a) The escapes are normative for every line; the wording and the form are not.**
  - Security: a path in an I/O line is the same untrusted text as a path in a header. Without the escapes, a path that contains a line feed could forge a diagnostic header on the next line, and a path could carry a terminal escape sequence.
  - Maintainability: one paragraph, and the existing rules apply.
- **(b) Also make the forms normative** (`vertex: ` and the phrases).
  - Tests and tools would gain little: the status already tells a usage or I/O error (2) from an internal error (3).
  - It freezes wording, which O4 deliberately left free for diagnostics.
- **(c) Leave it open.** A conforming compiler could write a raw path in an I/O line. That undoes what the amendment to O4 achieved.

**Evidence.**
- The specification's own reason for escaping, in 6.2: "A source path and a source file are untrusted text, and a diagnostic is read on a terminal." This holds for every line that quotes a path, an argument or an operating system's message.
- ADR-0006's amendment on escapes: "Diagnostics for programs to read would be a separate, structured output." The other lines are no more for programs to parse than headers are.

**Answer: (a).** Same as implemented, since every line is already escaped this way.

**What would change it:** a structured output for tools, which would have its own rules.

**Specification text.** Section 6.2, "Escapes in a diagnostic". A new paragraph goes after "Text in a right-to-left script is still laid out by the terminal's own bidirectional rules." and before the table of kinds:

> The compiler's other lines are escaped the same way (C5). Everything `check` and `build` write goes to standard error: the diagnostics, and the lines that report a usage error, a source that cannot be read, an output that cannot be written or replaced, and an internal error. The wording of those other lines is not normative. A path or other command-line argument that one of them quotes is written by the three rules for `<path>`, and the rest of its text by the rule for `<message>`, so that each is one line.

The paragraph adds no table row beginning with `` | ` ``. The test that holds the table of kinds equal to the compiler's list (`compiler/diagnostics/tests.rs`, `kinds_match_the_table_in_the_specification_file`) reads exactly those rows, so it is unaffected. No kind is added.

### C6 — The number of diagnostics (question 7)
**Question.** Should the number of diagnostics the command writes be capped?

**Today.** Every diagnostic of the failing phase is written.
- `vertex check` on 1,048,576 bytes of `@`, at `3d02aeb`, debug build: status 1, 1,048,576 header lines, 69,143,488 bytes of standard error, 1.11 s, 117,844 KiB peak (GNU `time`). That is 65.9 bytes of standard error for each byte of source, with the 8-byte path `at1m.vtx`. Each header also repeats the path, so a longer path gives more.
- At the 16 MiB limit, the handoff of VTX-010 measured 16,777,216 lines, 5.29 s and 1.85 GB peak with the release build. By scaling the bytes above, that is about 1.1 GB of standard error. That figure is not measured.

**Options.**
- **(a) No cap.** This is implemented.
  - Security: a hostile source of 16 MiB makes about 1.1 GB of log, bounded only by Z1 and the length of the path.
  - Developer experience: on a terminal the first error, the one O5 requires and the one to fix first, scrolls away under the rest.
- **(b) A cap in the command:** at most 100 header lines, then one line saying how many more the phase found, for example `vertex: 1048476 more errors not shown`.
  - Security: standard error is bounded to about 100 lines whatever the source.
  - Correctness: O5 requires only the first error, so a cap is within "it may report more". O7 still holds, since both commands write through the same function.
  - Performance: less writing. Memory is unchanged, since the phases still collect every diagnostic. That is not the problem: 1.85 GB is below what ADR-0009 accepts for a build.
  - Developer experience: a user who wants every error cannot have them. A later option could give them.
- **(c) A cap in the specification.** Every implementation would write the same number of headers. Nothing needs that, since tests read only the first header.
- **(d) Report only the first error.** O5's minimum. It throws away the help a second error gives, for example in a file with two misspelt names.

**Evidence.**
- Observed here: gcc 15.2.0 and rustc 1.100.1 have no cap. Both reported all 5,000 errors of a function with 5,000 distinct unknown names, and rustc ended with "aborting due to 5000 previous errors".
- From memory, not checked here: Clang stops after 20 errors by default (`-ferror-limit`), javac after 100 (`-Xmaxerrs`), and Go's compiler after 10 unless given `-e`.
- So compilers disagree, and the evidence from practice is thin. The case for a cap rests on the measured output volume and on the first error being the one that matters.

**Answer: (b), with 100 as the cap.**
- The number is a judgment between Clang's and Go's small caps and no cap at all. It is not normative, and nothing in the specification changes.
- The closing line is a line of C5: escaped, with wording that is not normative.

Different from VTX-010. **What a user would see change:** a source whose failing phase finds more than 100 errors would give 100 header lines and one more line with the number left out. The first header and the status would be the same, and so would every source with 100 errors or fewer. The tests of VTX-010 that count 16,777,216 lines would change with it. Follow-up: see "Follow-up".

**What would change it:**
- Users who need every error, which would argue for an option rather than no cap.
- A measurement showing that the volume is not a problem where logs are kept.

**Specification text.** None. O5 already allows any number from one to all.

### C7 — An output path that names no file (question 8)
**Question.** Is an output path that names no file a usage error ("bad arguments") or "an output that cannot be written"? Such paths are `""`, `.`, `x/..`, `x/.` and `out/`. The status is 2 either way; only the time of the report differs.

**Today.** Status 2, after the phases, and nothing is created. Observed:
- `build ok.vtx -o ''` → `vertex: : cannot write the output: the output path names no file`.
- `-o .` and `-o sub/..` give the same reason.
- `-o sub/.` gives `Device or resource busy (os error 16)`, from `rename`.
- `-o out/` gives `Not a directory (os error 20)`, also from `rename`.
- With a rejected source, `build bad.vtx -o ''` exits 1 with the diagnostic.

The handoff of VTX-010 lists `x/.` and `out/` among the paths reported as naming no file. They have the same status and the same timing, but the operating system's reason, not that sentence.

**Answer.** The specification already decides it. O7 says that until the phases pass, `build` "reports no error about the output path". An output path that names no file is an error about the output path, so it is reported after the phases, as an output that cannot be written. That is how VTX-010 implemented it.

C3 is not an exception to this. C3 judges the shape of a word on the command line, the same way for both operands, before anything else (C4). Everything about what an operand names, the empty path included, is a matter for the file system, and for the output only after the phases.

Same as implemented.

**What would change it:** an option that makes the output path optional, such as a default output name. That would undo O3.

**Specification text.** None.

### C8 — An output path that is the source (question 9)
**Question.** Should `build` refuse an output path that names the source file?

**Today.** `vertex build same.vtx -o same.vtx` exits 0. The source has been replaced by the executable (`file same.vtx`: "ELF 64-bit LSB executable"). The source was read first, and the rename then replaced it. With a rejected source, the exit is 1 and nothing is touched (O7).

**Options.**
- **(a) Allow it.** This is implemented. A typing mistake destroys the user's source whenever the source is valid. That is a loss of data the user did not ask for, and requirement 4 forbids it.
- **(b) Refuse it, with status 2 after the phases**, when the output path names the file the source was read from: the same device and inode, after symbolic links are followed, as `test -ef` compares two files.
  - This covers `a.vtx` and `./a.vtx`, a symbolic link in either direction, and `/dev/stdin` when standard input is the source file.
  - It also refuses a hard link to the source. Replacing that name would not lose the source, because its other name keeps it. Refusing it is the conservative side, and it keeps the rule the one that `test -ef` states.
- **(c) Compare the paths as text.** This misses `./a.vtx` and symbolic links.
- **(d) Refuse it before the phases, as a usage error.** It is an error about the output path, which O7 places after the phases.

**Evidence.**
- Observed here: gcc exits 1 with "input file 'same.c' is the same as output file". rustc exits 1 with 'the input file "same.rs" would be overwritten by the generated executable'.
- Both refuse `./a.c` against `a.c`, and a symbolic link in either direction.
- Both allow a hard link. They replaced its name and kept the source.
- Both check before compiling. Vertex cannot, by O7, and nothing is lost by checking after.

**Cost of the check.**
- One `fstat` of the open source, through `File::metadata`, and one `stat` of the output path, through `fs::metadata`. Both are in the standard library. The device and inode come from `std::os::unix::fs::MetadataExt`, without `unsafe` (requirement 6).
- The `stat` and the rename are two steps. Between them another process can change what the output path names. C9 discusses that window; the same reasoning holds here.

**Answer: (b).** Different from VTX-010. **What a user would see change:** `vertex build a.vtx -o a.vtx`, and the same through `./` or a link, would exit 2 with a line such as `vertex: a.vtx: cannot write the output: it is the source file` (wording not normative). The source would be kept. A rejected source would still exit 1. Follow-up: see "Follow-up".

**What would change it:** a use for compiling a file over itself. None is known.

**Specification text.** Section 6.1, a new bullet after "The output file is created executable, subject to the process umask (O3).":

> - `build` does not replace the source: when the output path names the file the source was read from, the same device and inode after symbolic links are followed, it exits with status 2 after the four phases, and the source is as it was (C8).

Section 6.1, the O2 bullet. Apply this once if C8 or C9 is accepted. The old words "`build` performs no operation on the output path other than that rename." become:

> `build` performs no operation on the output path other than looking at what it names and that rename.

Section 6.1, a new line directly after "It does not cover a system crash or a power failure.", which ends the paragraph on the guarantee about the output path. Also once for C8 or C9:

> Looking and renaming are two steps, and nothing makes them one: if another process changes what the output path names between them, the rename replaces whatever is there then. C8 and C9 guard against a mistake on the command line, not against a process that can write the destination directory, which could replace or remove the output path itself.

Section 6.3, row 2. Also once for C8 or C9. The old words "an output that cannot be written" become "an output that cannot be written or that section 6.1 does not let it replace".

### C9 — An existing output that is not a regular file (question 10)
**Question.** Should `build` refuse to replace an existing output that is not a regular file, such as a FIFO, a socket or a device node? What does that cost in a race between the check and the rename?

**Today.** O1 says "An existing file is replaced". Observed:
- `build ok.vtx -o out.fifo` on a FIFO: exit 0, and `out.fifo` is now a regular executable that exits 120.
- `-o link` on a symbolic link: the link itself is replaced, and the file it named is kept.
- `-o d` on a directory: exit 2, `Is a directory (os error 21)`, from `rename`.
- `-o /dev/null` as an ordinary user: exit 2, `Permission denied (os error 13)`, because the temporary file cannot be made in `/dev`.

As root the temporary file can be made: `/dev` here is a `devtmpfs` owned by root with mode 755. The rename would then replace the device node `/dev/null` with a regular file, for every process on the machine, until `/dev` is repopulated. **Not run**: nothing here runs as root. This follows from the trace of a build, which makes the temporary file with `O_CREAT|O_EXCL` in the destination directory, `fsync`s it and calls `rename`, and from the permissions of `/dev`.

**Options.**
- **(a) Replace whatever is there except a directory.** This is implemented.
  - Simple, and O2's guarantee is exactly as written.
  - Security and correctness: as root, `-o /dev/null`, a common way to throw output away, breaks the machine's `/dev/null`. A FIFO or socket someone made on purpose disappears.
- **(b) Refuse, with status 2 after the phases, an existing output that is neither a regular file nor a symbolic link.**
  - The check is an `lstat` (`fs::symlink_metadata`) just before the rename, in the standard library.
  - A symbolic link is still replaced, the link and not its target. That is what every compiler observed here does, and it never touches the target.
  - Security and correctness: a device, a FIFO or a socket is never replaced by mistake.
  - Developer experience: `-o /dev/null` gives status 2 for everyone. It gives 2 today for every user but root, so only root sees a change.
  - Cost: the check and the rename are two steps (below).
- **(c) Write into a non-regular output instead of replacing it**, as GNU ld and LLVM's lld do.
  - `-o /dev/null` would work as a way to throw output away.
  - It gives up O1 and O2 for those outputs.
  - Opening a FIFO for writing blocks until a reader comes. rustc hung that way here (below).
  - As root, `-o /dev/sda` would write an executable over a disk. This is worse than (a) for priority 1.
- **(d) Make it atomic with `renameat2`.**
  - `RENAME_NOREPLACE` refuses every existing file, regular ones too, which O1 must replace. `rename` has no flag for "only if regular".
  - `RENAME_EXCHANGE` followed by a swap back if what came out was not regular leaves the old node under the temporary name for a moment. If the process dies then, or the cleanup of O2 runs, it is lost.
  - The standard library offers neither flag, and calling one needs `unsafe` or a crate (requirement 6).

**Evidence.** Observed here:
- **GNU ld 2.46** (through gcc 15.2.0):
  - for an existing regular file or symbolic link, it calls `unlink` and then `open` with `O_RDWR|O_CREAT|O_TRUNC` (trace). It does not use a temporary file, so a killed link leaves a partial output, which is what O2 prevents;
  - for a FIFO, it does not unlink. It opened the FIFO for writing and failed with "final link failed: Illegal seek", exit 1, and the FIFO stayed;
  - `gcc ok.c -o /dev/null` exits 0 and leaves the device alone.
  - From memory: ld's `unlink_if_ordinary` from libiberty unlinks only regular files and symbolic links, and was written so that root does not delete `/dev/null`.
- **rust-lld**, the linker of rustc 1.100.1 here:
  - for a missing or regular output, it makes `r.reg.tmp<hex>` with `O_EXCL` and renames it over the output (trace);
  - for a FIFO, it opened the FIFO itself with `O_WRONLY|O_CREAT|O_TRUNC` and wrote the whole executable into it (a reader got 4,486,448 bytes);
  - rustc then opened the FIFO for reading and blocked until `timeout` killed it at 20 s, leaving its intermediate files;
  - `rustc ok.rs -o /dev/null` as an ordinary user exits 1, "couldn't create a temp dir ... at path /dev/rmeta…".
  - From memory: LLVM's `FileOutputBuffer` writes a non-regular output in place on purpose, with a comment that it does not want to replace `/dev/null` with a regular file.

So neither compiler replaces a FIFO or a device with a regular file. Vertex does.

**The race, which is the cost of (b).**
- The `lstat` and the `rename` are two system calls. If something replaces the output's directory entry between them, the rename replaces what is there then.
- To do that, a process must be able to write the destination directory. Such a process can already unlink or rename the output itself, so the window gives it nothing it lacked.
- In a sticky directory such as `/tmp`, another user can make an entry under the output's name only while none exists. If one makes a FIFO there in the window, the rename replaces that FIFO with the executable, which is what happens today with no check at all.
- Making a device node needs `CAP_MKNOD`.
- So the window cannot be used to damage anything the attacker could not damage anyway. What it costs is the strength of the statement. The check protects against a mistake on the command line, such as root typing `-o /dev/null`, and is not a security boundary. The specification text says so in those words.
- The window can be made short: check just before the rename, after the executable has been written and flushed. It cannot be closed (option (d)).

**Answer: (b).** Different from VTX-010. **What a user would see change:**
- `build -o <fifo>`, `<socket>` or `<device>` would exit 2 with a line such as `vertex: out.fifo: cannot write the output: it is not a regular file` (wording not normative), and the FIFO, socket or device would stay.
- As root, `-o /dev/null` would exit 2 instead of replacing `/dev/null`.
- A directory gives 2 as today, perhaps with this reason instead of the operating system's.
- A rejected source still gives 1 whatever the output is (O7).

Follow-up: see "Follow-up".

**What would change it:**
- A need to build into a pipe or a device. That would argue for (c) for FIFOs only, with a separate decision about blocking, and never for block devices.
- A standard-library way to make the rename conditional, which would close the window.

**Specification text.** Section 6.1, the O1 bullet. The old words "An existing file is replaced (O1)." become:

> An existing regular file is replaced, and so is a symbolic link: the link itself, not the file it names (O1, C9).

Section 6.1, a new bullet after C8's (after the O3 bullet if C8 is not accepted):

> - `build` does not replace an existing output that is neither a regular file nor a symbolic link, such as a directory, a FIFO, a socket or a device: it exits with status 2 after the four phases, and the output path names what it named before (C9).

Then the three changes listed under C8 for "C8 or C9": the O2 bullet, the paragraph on the two steps, and row 2 of section 6.3.

### C10 — The temporary file's name (question 11)
**Question.** Should the temporary file's name be specified?

**Today.** The name is `.vertex-<pid>-<16 hex digits>.tmp`, made with `O_CREAT|O_EXCL` in the destination directory. Observed: `./.vertex-3098179-7d7b7c9772c32882.tmp`. The digits are a SipHash keyed by the standard library's OS-seeded `RandomState`. At most 64 names are tried; then the status is 2.

**Options.**
- **(a) Leave the name to the implementation, as today.**
  - The fixed length cannot fail with `ENAMETOOLONG` where the output's own name is near the 255-byte limit.
  - The leading dot keeps it out of `ls`.
  - `O_EXCL` never follows a planted link, and the name cannot be predicted.
- **(b) Specify a pattern**, so that someone can find a file a killed build left behind (O2 allows one). That would fix a detail for every implementation without any test that needs it.
- **(c) Derive the name from the output's**, as rust-lld does (`r.reg.tmp<hex>`, observed). A leftover can then be traced to its output, but this fails on long names.

**Evidence.** Section 6.1 asks only that the file be in the destination directory. The handoff of VTX-010 lists the tests: `O_EXCL` against a planted link, the 64 attempts, 1,000 names of 16 digits.

**Answer: (a)**, with no specification text. Same as implemented.

**What would change it:** reports of leftover files that users cannot attribute. That would be an argument for (c), with a fallback for long names.

**Specification text.** None.

### C11 — Flushing before the rename (question 12)
**Question.** Is the cost of `sync_all` before the rename wanted?

**Today.** The trace of a build shows `fsync` on the temporary file, then `rename`. Neither gcc 15.2.0 nor rustc 1.100.1 makes any `fsync`, `fdatasync`, `sync_file_range`, `syncfs`, `sync` or `msync` call when building to a regular file (traced here: none).

**Options.**
- **(a) Keep it.** This is implemented.
  - A write error that a file system reports late, at flush and not at `write`, fails the build before the rename. Over NFS or under some quotas that is where it appears.
  - Correctness: without it, such an error would let the rename replace a good executable with a short one, and `build` would exit 0. The file is renamed while still open, and Rust ignores the result of the final `close`, so nothing else would notice.
  - Performance: one flush per build, proportional to the size of the executable.
- **(b) Drop it**, as gcc and rustc do. Faster, at the price above.
- **(c) Also flush the directory after the rename**, so that the rename survives a crash. O2 does not cover a system crash, so this buys nothing the specification promises.

**Evidence.** Section 6.3 says status 0 means "the output was written". A short output with status 0 contradicts it, so the specification already needs the late error to be caught. `sync_all` is how this implementation catches it. ADR-0006's requirement that "a failed build never damages a previous good executable" says the same.

The cost was not measured on a disk. `/tmp` here is a `tmpfs`, where `fsync` does nothing measurable, and nothing was written outside the scratch directory. The handoff of VTX-010 did not measure it either.

**Answer: (a)**, with no specification text. Correctness comes before performance. Same as implemented.

**What would change it:** a measurement on a disk showing that the flush dominates the time of ordinary builds. Even then, correctness would keep it unless a cheaper way to see a late error is found.

**Specification text.** None.

### C12 — A thread that cannot start (question 13)
**Question.** When the thread that does the work cannot be started, is that an internal error (3) or an I/O error (2)?

**Today.** VTX-010 runs the work on a thread with a 16 MiB stack. Observed under `ulimit -p 1` (dash): `vertex check ok.vtx` exits 3 with `vertex: internal error: cannot start the compiler's thread: Resource temporarily unavailable (os error 11)`.

**Options.**
- **(a) Status 3.** This is implemented.
  - Neither 0 nor 1, so continuous integration blames neither the program nor success.
  - The line names the cause.
  - But nothing is defective, and ADR-0009 objected to calling something that is not a defect an internal error.
- **(b) Status 2.** Status 2 means bad arguments or unreadable or unwritable files. Calling a refusal by the operating system "bad arguments" would mislead.
- **(c) Unspecified, as running out of memory already is; the implementation keeps (a).**
  - The thread fails for the same reasons as an allocation: memory for its stack, or a limit on processes.
  - Section 6.3 already leaves "what happens when it runs out of memory" open, and in this implementation that is an abort, outside the four statuses.
  - Specifying 3 for the thread while memory stays open would be uneven.

**Evidence.** Observed here under the same limit:
- gcc exits 1 with "cannot execute '.../cc1': posix_spawn: Resource temporarily unavailable". That is its status for any error.
- rustc 1.100.1, the toolchain binary called directly, panics with "Unable to install ctrlc handler … Resource temporarily unavailable" and exits 101.
- Through the rustup proxy, it is the proxy that panics, in tokio, and also exits 101.

No compiler gives this a status of its own.

**Answer: (c).** The specification says plainly that it does not decide this, and the command keeps status 3 and its line. Same as implemented.

**What would change it:** a decision to give resource exhaustion its own status, which would then cover memory too.

**Specification text.** Section 6.3, the last sentence. The old words "The memory and the time a compiler needs are not specified, and neither is what happens when it runs out of memory." become:

> The memory, the time and the other resources of the operating system that a compiler needs, such as a thread or a process, are not specified, and neither is what happens when the system does not grant them (C12).

### C13 — A standard error that cannot be written (questions 14 and 15)
**Question.** What status do `check` and `build` give when standard error cannot be written?

**Today.** A failed write is ignored, writing stops at the first failure, and the status is the one the command was about to return. Rust ignores SIGPIPE, so a reader that has gone gives `EPIPE`, not a signal. A full pipe blocks like any write. Observed: `vertex check bad.vtx` exits 1 with standard error closed (`2>&-`) and also with standard error a pipe whose reader exited before the command started.

**Options.**
- **(a) The status is unchanged, and what could not be written is lost.** This is implemented.
  - Correctness: status 1 keeps meaning "the source was rejected", which is about the source and not the terminal.
  - Requirement 2 holds.
- **(b) Status 2 when a diagnostic could not be written.** The status of a rejected program would then depend on where its errors were going.
- **(c) Die by SIGPIPE, as C programs do by default.** The shell sees 141, which is not one of the four statuses.

**Evidence.**
- ADR-0005 T1, for the generated program's traps: "The exit status is the guarantee and the message is best effort", with status 70 whether standard error is open, closed or a pipe whose reader has gone. The compiler has the same reasons.
- Observed here: with standard error closed, gcc and rustc both exit 1. With a pipe whose reader has gone, gcc exits 2 instead of its usual 1, and rustc is killed by SIGPIPE (bash reports 141). Both change their status with the state of standard error; Vertex does not.
- From memory: GNU coreutils programs report a failed write to standard output and exit non-zero. That concerns standard output, the program's product, which for `check` and `build` is the exit status and the executable, not the text.

**Answer: (a)**, stated. Standard output is covered by the same sentence, since C2's help is the only thing written there. Same as implemented.

**What would change it:** a structured output for tools (C5), where losing the output might deserve a status of its own.

**Specification text.** Section 6.3, a new paragraph directly after the table of statuses, before "The compiler turns a Rust panic into status 3":

> The status does not depend on whether standard error or standard output can be written. When the stream is closed, or is a pipe whose reader has gone, the compiler exits with the status it would otherwise have exited with, and what it could not write is lost; a write that blocks makes the compiler wait, as any write would (C13). This is the rule of section 5.2 for a trap.

### C14 — The position of invalid UTF-8 (question 16)
**Question.** When a sequence begins with a valid lead byte and a later byte is wrong, is the position "the first byte at which the source stops being valid UTF-8" the lead byte or the wrong byte?

**Today.** The lexer of VTX-004 reports the lead byte. It is `std::str::from_utf8(...).valid_up_to()`, the first byte after the longest valid prefix (`compiler/lexer/mod.rs`, `decode`). Observed:
- `// a` then `C3 28` on line 2 → `u1.vtx:2:5`, the `C3`;
- `// ` then `E2 82` at the end of the file → `2:4`;
- `// ` then `ED A0 80` → `1:4`;
- `//x` then `F0 80 80 80` → `1:4`;
- a file that is just `C3 28` → `1:1`.

All are `error[invalid-token]: the source is not valid UTF-8`.

**Options.**
- **(a) The first byte after the longest prefix of the source that is valid UTF-8.**
  - Correctness: one definition, computable by any decoder, with no choice left.
  - Rust's `valid_up_to` computes it. Python's `UnicodeDecodeError.start` is 0 for each of the four sequences above (checked here).
  - It matches Unicode's practice of treating the lead byte as the start of the ill-formed subsequence (from memory: the "maximal subpart" of section 3.9).
- **(b) The first byte that cannot continue the sequence** (`28` in `C3 28`). For a cut-off sequence at the end of the file there is no such byte, so this needs a second rule.

**Evidence.** The rule 1 of section 6.2 for paths already treats each byte of a cut-off sequence on its own (`\x{e2}\x{82}`). That is consistent with (a): the bytes of a sequence that cannot be completed are not part of any character.

**Answer: (a)**, with the words made exact. Same as implemented, by the lexer of VTX-004.

**What would change it:** nothing foreseen. A reporting position inside the bad sequence would also need (b)'s second rule.

**Specification text.** Section 6.2, the table of kinds, row `invalid-token`, column "Position". The old words "for invalid UTF-8, the first byte at which the source stops being valid UTF-8" become:

> for invalid UTF-8, the first byte after the longest prefix of the source that is valid UTF-8

Section 6.2, a new sentence directly after the table, before "The compiler must report the first error in source order":

> In the bytes `C3 28` that is the `C3`: the sequence it begins cannot be completed, and `28` is the character `(`. The same rule places a sequence cut off by the end of the file, an encoded surrogate and an overlong encoding at their first byte (C14).

The table keeps its rows. Only the third cell of an existing row changes, and the test of the kinds reads the first. No kind is added.

### C15 — The umask (gap 4)
**Question.** Is it acceptable that a umask masking the execute bits, such as 0177, gives an output that cannot be run?

**Today.** The temporary file is created with mode 0777 and the umask applied. Observed:
- under `umask 0177`, `build` exits 0 and the output is `-rw-------`, and the shell cannot run it (126);
- under `umask 0022`, the output is `-rwxr-xr-x`.

gcc 15.2.0 gives the same two modes (`-rw-------` and `-rwxr-xr-x`, observed).

**Answer.** I agree with the reviewer of VTX-010 that the specification decides this. Section 6.1 (O3) says "The output file is created executable, subject to the process umask". "Subject to the umask" means the umask may take bits away, the execute bits included. That is what every Unix tool that creates a file does, gcc included. No new text.

One point is not settled by those words: whether "executable" means all three execute bits requested (0777) or only some. VTX-010, GNU ld and rust-lld all request 0777 here. I record this for the guardian and propose no text.

Same as implemented.

**Specification text.** None.

## Follow-up
The four answers that differ from VTX-010, C2, C6, C8 and C9, change the command and nothing else. I propose one task for the coordinator to add, "Command behaviour of ADR-0010". It is VTX-022 if nothing else is added first; the number is the coordinator's to give.
- Allowed paths: `tools/cli/`.
- Depends on: VTX-021.
- Acceptance: the command implements C2, C6, C8 and C9, each as accepted, or as proposed if its handoff says so. Tests are written first, and each of these is shown by a test that fails without the change:
  - `--help` and `-h` with status 0 and on standard output;
  - `--version` still a usage error;
  - 100 headers and one closing line for a source with 101 errors and for 16 MiB of `@`, with 100 errors written in full;
  - the source refused under its own name, through `./`, through a symbolic link either way, and as a hard link, with a rejected source still giving 1;
  - a FIFO, a socket and a directory refused, a symbolic link replaced and its target kept, and a rejected source still giving 1.
- The tests of VTX-010 that pin today's behaviour (`usage.rs` for `--help`, `limit.rs` and the measurements for the line count, `output.rs` for the FIFO) change with it.

If C2 is accepted and C6, C8 and C9 are not, the task is only C2, and the other way round. The answers that are the same as VTX-010 change no code.

VTX-011 (conformance) depends on this task. It may add fixtures for the accepted text:
- C1 to C4: statuses of the command line;
- C8 and C9: statuses of the output;
- C13: the status with standard error closed;
- C14: positions of invalid UTF-8.

Its paths are `tests/conformance/` and `examples/`.

## Amendments
If accepted, the answers amend these earlier records. None of them is edited by this task.

| Answer | Amends | How |
| --- | --- | --- |
| C1, C3, C4 | ADR-0006 O3, O6, O7 | O6's "bad arguments" gets a definition: any command line of neither form. O7's guarantee is said of command lines of the two forms. |
| C2 | ADR-0006 O6 | Status 0 gains a second meaning, `--help` or `-h`. The command writes standard output for that alone. |
| C5 | ADR-0006, its amendment on escapes | The escapes extend from diagnostics to every line the compiler writes. |
| C8, C9 | ADR-0006 O1, O2 | O1's "An existing file is replaced" becomes "an existing regular file or symbolic link", and not the source. O2's "no operation on the output path except the rename" gains a look at what the path names. |
| C12 | ADR-0009 Z4 | Its last sentence, "what happens when it runs out of memory is not specified", extends to the other resources of the operating system. |
| C13 | ADR-0006 O6 | The status does not depend on whether the streams can be written. |
| C14 | ADR-0006 O8 | A cell of the table O8 refers to is worded exactly. No record states the position in other words. |
| C6, C7, C10, C11, C15 | nothing | |

If any answer with specification text is accepted, the specification's header changes in the same commit:
- "the Claude coordinator for ADR-0009." becomes "the Claude coordinator for ADR-0009 and ADR-0010.";
- "Decision records: ADR-0002 to ADR-0006, ADR-0008 and ADR-0009 in `docs/decisions/`." becomes "Decision records: ADR-0002 to ADR-0006 and ADR-0008 to ADR-0010 in `docs/decisions/`."

This range does not take in ADR-0007, which is only proposed.

## Consequences and risks
- If C1 to C4 are accepted, the command line is closed. Every new option, `--emit-ir` included, becomes a change of the specification. That is the price of conformance being able to test the command line.
- C2 makes standard output part of the interface for the first time, for the usage alone.
- C8 and C9 add a check whose window cannot be closed with the standard library. The specification says so, rather than promising more than a `rename` can give.
- Running as root has not been tried, by VTX-010 or by this task. The damage to `/dev/null` under C9 is argued from the trace and the permissions of `/dev`, not seen.
- C6's number, 100, is a judgment, not a measurement. Two of the five compilers named here were run and have no cap. The three that cap are named from memory.
- Several answers rest on what gcc and rustc do. Those are two compilers on one host at one version each. Their behaviour is evidence of practice, not a requirement.

## Validation
For this task: the record has an answer to each of the sixteen questions, and it changes no code and no specification text. `orchestration/checks.sh` passes, which includes the test that holds the table of kinds equal to the compiler's list.

For the acceptance commit of any answer with specification text: the specification gains exactly the text quoted under that answer. After it, the test of the kinds still passes, since no row beginning with `` | ` `` is added and no first cell changes.

For the follow-up task: the tests listed under "Follow-up", written first.

## Review
None yet.

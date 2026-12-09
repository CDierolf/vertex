# ADR-0009 — Source size limit
Status: Accepted
Date: 2026-12-09 (proposed and accepted)
Authors: Claude (Claude Code; coordinator session; task VTX-020)
Reviewers: Claude specification guardian agent: no objection with corrections at `29f2ead` and again at `ec4331b`. Claude reviewer agent: changes requested at `29f2ead`, approved at `ec4331b` with suggestions that did not block. Both are same-vendor agent reviews, not independent ones. Their findings are in this record; see "Review" at the end.
Decision authority (owner or delegated agents): the coordinator, under GOVERNANCE.md ("Delegated engineering authority"). The record changes which files are v0.1 programs, so it is a foundational change and is accepted the way the first row of the table in `.claude/skills/vertex-rfc/SKILL.md` says: after a specification guardian's report of exactly what changes for a user of the language and a reviewer agent's approval of the record. It is an ADR and not an RFC because it answers a case the specification did not decide, met while implementing (the third row), as ADR-0008 did. The owner is told when it is accepted and may overrule it.
Decision evidence (PR and reviewed SHA): pull request #37, where both agents' reports are posted in full. The guardian's report and the reviewer's approval are of `ec4331b`; CI passed both jobs on it. Accepted by the coordinator session on 2026-12-09 in the commit that follows `ec4331b`, which makes the corrections the two asked for at `ec4331b` and sets this header, and which both were asked to confirm before the merge.
Supersedes: none. Amends ADR-0006: O8 gains a fourteenth kind, and the phases of O5 no longer each run "over the whole file", since decoding may stop at the limit. Amends a consequence of ADR-0003: a byte-order mark is `invalid-token` at 1:1 only in a file within the limit.

## Question
What do `vertex check` and `vertex build` do with a source file that every stage before code generation accepts and that the code generator cannot encode?

## Context
The code generator of VTX-009 can refuse a program that every earlier stage accepted.
It has two limits of its own, both from the signed 32-bit fields of the x86-64 encodings it uses, and the ELF writer has a third:

- a function whose frame, 8 bytes for each slot and each value, is larger than 2,147,483,632 bytes (`FrameTooLarge`: more than 268,435,454 slots and values);
- code in which a jump, a call or the address of a message has to reach farther than 2 GiB (`CodeTooLarge`);
- an executable whose size or addresses overflow the layout of the file (`LayoutOverflow`).

The specification says nothing about any of them.
Section 6.3 has four exit statuses, and none of them fits:

- status 1, "the source program was rejected", is ruled out by O7: `check` and `build` exit 1 for exactly the same sources, and `check` does not lower the program or generate code;
- status 3 is "internal compiler error", and a limit that a correct compiler meets on a valid program is not a compiler error;
- status 2 is for arguments and files.

So today a source file exists that `check` calls a valid v0.1 program and that no status describes when `build` is asked to compile it.
VTX-010, the command-line tool, has to give that case a status, and the specification has to say which.

### How much code a byte of source can make
A bound, read off the code generator by the reviewer of this record and not by its author.
The most bytes of code for one item of the IR:

| IR item | Bytes of code at most |
| --- | --- |
| integer literal | 17 |
| load of a slot | 14 |
| store to a slot | 14 |
| `-` and `!` (unary) | 17 and 24 |
| `+` and `-`, `*`, a comparison | 24, 25, 31 |
| `/` and `%` | 73 and 69 |
| call | 26, and 8 for each argument |
| jump, branch, return | 5, 21, 12 |
| the start of a function | 11, and 7 or 14 for each parameter |
| an operand kept across a later operand that contains `&&` or `\|\|` | 28 more (a store and a reload), at most once for each operand |

Charge each item to one token of the source.
A binary operator then costs at most 73 + 28 = 101 bytes, `&&` or `||` 68, a comma 36, the name of a callee 26, and the first token of an operand at most 26.
A binary operator is always followed by the first token of an operand, so any two bytes of source next to each other make at most 127 bytes of code.
The start of a function stays under 36 bytes for each byte of its declaration.
That is **at most 63.5 bytes of code for each byte of source**, plus a few hundred bytes that do not depend on the source (the start code and the trap routines), and at most **2 slots and values for each byte of source**.
Nothing grows faster than the source: a call costs by its arguments and a prologue by its parameters, padding is at most 8 bytes, each operand is kept at most once, unreachable code makes none, and the language has no inlining, no generic code and no construct that the compiler repeats.

Measurements agree with the bound and come nowhere near it.
The author's, on `e683f82`, optimised build, Rust 1.100.1, with a scratch test that is not in the repository; the reviewer reran them, got the same numbers, added the first row and the row of the call of 200 arguments, and counted the slots and values of the `&&` row.
Each line is repeated in `main`.

| Line | Code bytes per source byte | Slots and values per source byte |
| --- | --- | --- |
| a call of 128 arguments, each `1/1…` (126 divisions) | 44.65 | 0.99 |
| `x=x/1/1…` (126 divisions by a literal) | 44.40 | 0.99 |
| `x=x/x/x…` (126 divisions) | 42.93 | 0.99 |
| `x=1%1%1…` (126 remainders) | 42.45 | 0.99 |
| `x=x/-x/-x…` | 34.38 | 1.00 |
| `b=b&&b&&b…` and the same with `\|\|` | 27.12 | 0.99 |
| a call of 200 literal arguments and a last one `b&&b` | 26.24 | 1.48 |
| `b=!!!…b` (126 operators) | 23.47 | 0.98 |
| `x=x+1+1…` | 20.29 | 0.99 |
| `x=---…x` (126 operators) | 16.69 | 0.98 |
| `b=x<x` | 12.17 | 0.67 |
| a call with twelve literal arguments | 11.59 | 0.48 |
| `x=1` | 7.75 | 0.50 |
| 50,000 functions of `return 0` | 1.49 | none to speak of |

The last column counts every instruction of the IR as a value in the author's rows, which is too many; the reviewer's rows (the first, and the two with `&&`) count the values.

By the bound, no source under 32 MiB reaches 2 GiB of code and none under 128 MiB reaches the largest frame.
By the measurements, the densest source found reaches them at about 46 MiB and at about 170 MiB.
The handoff of VTX-009 first said "several gigabytes"; its reviewer measured about 100 MB with a less dense line.

### What a file of that size costs to compile
The whole compiler, from source text to the bytes of the executable, optimised build.
The program that makes the most code is not the one that needs the most memory.

| Source | `x=x/1/1…`: executable, time, peak memory | `b=b&&b&&b…`: peak memory |
| --- | --- | --- |
| 1 MiB | 44 MiB, 0.35 s, 0.39 GiB | 0.55 GiB |
| 4 MiB | 178 MiB, 1.5 s, 1.5 GiB | 2.21 GiB |
| 16 MiB | 711 MiB, 6.1 s, 6.1 GiB | not measured: stopped by the 10 GB cap of the run at 7.66 GiB; about 8.8 GiB by scaling |

The first column is the author's and the reviewer's; the second is the reviewer's.
The sources are whole lines, so the "16 MiB" one was 16,777,267 bytes, 51 more than the limit decided below.

## Requirements
1. Every source file has a specified outcome for `check` and for `build`, and O7 keeps holding: a file that `check` accepts is not refused by `build` for what it contains.
2. The rule is deterministic and testable: the same file is accepted or rejected by every build of the compiler, and by any other compiler of v0.1.
3. A rejection is a diagnostic in the form of section 6.2, not a crash and not an "internal error" for something that is no defect.
4. Ordinary programs never meet the limit.
5. The rule can be relaxed later without breaking a program.
6. The answer does not depend on how one code generator happens to encode a division.

## Alternatives
Each is weighed against the requirements and against the ordered priorities of `PILLARS.md`: security and correctness, then performance, then developer experience, then reliability and maintainability, then independence.

1. **Status 3 for a program too large to generate.** No change to the list of statuses. Correctness: it calls a correct compiler's refusal of a valid program an internal error. Developer experience: it tells the user to report a defect that is none. Reliability: whether a file builds depends on the encodings of this code generator (fails requirements 3 and 6).
2. **A fifth exit status, for `build` only: "the program exceeds a limit of this compiler".** Honest and small, and what C does: the standard lists translation limits that every implementation must reach and leaves what lies beyond them to the implementation. Correctness and reliability: "valid v0.1 program" and "can be built" become different sets with a boundary no one can state without the code generator in hand; it moves whenever an instruction's encoding changes, no conformance fixture can sit on it, and a second implementation draws it elsewhere (fails requirements 2 and 6). Independence: a specification that leaves the boundary to each implementation is less of a specification.
3. **Status 1 from `build` alone.** What `javac` does with a method over the 64 KiB a class file allows: an error, "code too large", from the back end, for source the language accepts. Ruled out by O7 as it stands; changing O7 so that `build` rejects sources that `check` accepts gives up the one promise `check` makes (developer experience), and leaves the boundary where alternative 2 leaves it.
4. **Have `check` lower and generate code too, so that both can report it.** Keeps O7 by making `check` a build without output. Performance: every `check` pays for the whole pipeline. It changes what O7 says `check` does, and still leaves the boundary where the code generator puts it.
5. **Leave it unspecified.** The command-line tool must exit with some status; leaving it open only moves the decision into VTX-010 unrecorded.
6. **A limit on the size of the source file, stated in the specification and small enough that the code generator's limits cannot be reached.** Chosen. It is what ADR-0008 did for nesting: the limit is where every implementation can see it and test it, and the stage that would have failed never meets the case. Security and correctness: every file has one specified outcome, and the size of the compiler's input is bounded before any stage runs. Developer experience: one more diagnostic kind, met by no program written by hand.

## Decision
- **Z1 Limit.** A source file contains at most 16,777,216 bytes (16 MiB). Every byte counts: a byte-order mark, comments, white space and line breaks.
- **Z2 Rejection.** A longer file is not a v0.1 program, whatever it contains. Both `check` and `build` reject it with status 1, and `build` reports nothing about the output path.
- **Z3 Diagnostic.** The diagnostic has the kind `source-too-large` and the position 1:1, and belongs to the first phase, decoding. A file longer than the limit has that one error and no other. The length is the number of bytes the source contains, not a size the file system reports, and the compiler decides on the first 16,777,217 bytes: it need not read or examine anything after them.
- **Z4 The code generator's limits.** No limit of code generation is a limit of the language. `build` must not refuse a program that passed the four phases because its code, a frame or the executable is too large to encode; a compiler that does has a defect, and reports it with status 3. Status 2 is as before. The memory and the time a compiler needs are not specified, and what happens when it runs out of memory is not specified either, as section 5.4 leaves a program's stack.
- **Z5 Direction.** A later version may raise the limit. It does not lower it.

## Rationale
- It is the only alternative that meets all six requirements. The boundary is a number in the specification; both commands see it; a second implementation rejects the same files.
- **Why 16 MiB.** With Z1, reaching a limit of the code generator needs more than 128 bytes of code, or more than 16 slots and values, for each byte of source. The bound under "Context" is 63.5 and 2: a factor of 2.0 on the code and 8 on the frame, by argument. The measurements are 44.65 and 1.48: factors of 2.9 and 10.8. At 32 MiB the bound leaves under one percent (64 needed, 63.5 and a constant shown), and 16 MiB is the largest power of two with a margin that is argued and not only measured.
- **Why not smaller.** The largest v0.1 programs that exist are the compiler's own measurements, which are generated: up to 10.1 MB (80,000 functions of eight parameters that call each other, in the measurement of VTX-009). A limit of 8 MiB would refuse that one, and a program must be one file in v0.1, so a generator has nowhere else to put its output. 16 MiB is some 400,000 lines of 40 bytes. The case for 8 MiB is memory: it would keep every build measured at the limit under about 5 GiB.
- **Why not larger for its own sake.** Starting low is the safe direction (Z5): raising the limit breaks no program, lowering it would. The limit also bounds what a hostile source file can make the compiler do, though the number was not chosen for that and the bound is not small: at the limit about 6 s and 6 GiB for the program that makes the most code, and about 9 GiB by the reviewer's estimate for the one that needs the most memory.
- **A new kind, and not `invalid-token` or `syntax`.** No token and no rule of the grammar is at fault, and a tool that reads the kind should be able to tell "this file is too large" from "this file has an error in it". ADR-0008 kept the list of kinds as it was because its check was a parsing check; this one is not a check of any phase that existed.
- **Position 1:1, and alone.** There is no place in the file that is wrong. 1:1 is what `missing-main` uses for an error that belongs to the file as a whole. Being the only error of such a file lets the compiler stop reading at the limit; a rule that also required the first invalid byte of a file of any length would make it read all of it. O5 holds as written: the error is in the first phase and at the first position.
- **Bytes, not lines or tokens.** The number of bytes is known before any stage runs, needs no definition beyond Z3's, and is what the bound is stated in.
- **Z4 is a requirement on code generation only.** It does not promise that `build` succeeds: O7 says it makes no such promise, and an output that cannot be written is still status 2. Nor does it promise that the compiler has the memory.

## What would change this decision
- A program that makes more than 128 bytes of code or 16 slots and values for each byte of source: Z1's number would then be too high for Z4, and the limit or the code generator has to change.
- A real program, not a measurement, that a person or a tool needs and that is larger than 16 MiB: the limit is raised, after the bound is shown to allow it, perhaps with smaller encodings.
- A decision to split programs over several files: the limit is then per file or per program, and this record is revisited.
- An owner's ruling that compiling must stay within a stated amount of memory: that is an argument for 8 MiB or less.

## Consequences and risks
- The specification gains a second normative number and a fourteenth diagnostic kind. Sections 2.1, 6.2 and 6.3 and the header change, in the change that accepts this record; the grammar does not.
- A valid v0.1 program of more than 16 MiB, if one exists anywhere, is no longer valid. None is in the repository. This is the one way the decision can break something, and Z5 is the way out.
- For a file over the limit, `build` exits 1 where an unwritable output path alone would have been 2, and an invalid first byte or a byte-order mark is no longer reported: the one diagnostic is `source-too-large`.
- The command-line tool reads at most one byte more than the limit, so the size of its input is bounded before any stage runs.
- The code generator and the ELF writer keep their errors and their typed results. What changes is what a caller does with them: by Z4 they are defects, and the tool reports them with status 3.
- Z4 rests on a property of this implementation that Z1 does not state: at most 128 bytes of code and 16 slots and values for each byte of source. It holds by the bound under "Context", whose premises are the largest encodings of today's code generator. A change to code generation or to lowering can spend the margin; the validation below turns the premises into tests so that such a change fails a test and not a user's build.
- Compiling a file at the limit can take 6 to 9 GiB. This decision bounds that and does not reduce it. On a machine with less, the compiler runs out of memory, which Z4 leaves unspecified.
- A program at the limit that the compiler builds need not run: the densest one has a frame of more than 100 MiB in `main`, beyond the usual 8 MiB stack (section 5.4).

## Validation
For VTX-010, which implements Z2 to Z4:
- A source of exactly 16,777,216 bytes that is a valid program is accepted by `check` and by `build`. One byte more is rejected by both with `source-too-large` at 1:1, status 1 and one header line, whatever the file contains: valid, an invalid token, invalid UTF-8 at the first byte, a byte-order mark, comments only.
- A file far beyond the limit, sparse so that it costs no disk, is rejected the same way without being read whole.
- With a source over the limit and an output path that cannot be written, `build` exits 1 and reports nothing about the output.
- These sources are generated by the tests, as the nesting tests generate theirs; no fixture of 16 MiB is committed.
- The premises of the bound: a test of the largest encoding of each item of the IR and of the start of a function, against the table under "Context".
- The bound itself: code at most 64 bytes for each byte of source and a constant, and at most 4 slots and values, asserted on the lines of the table, on lines with kept operands and arguments on the stack, on `else if` chains, and on every program the existing random generators make.
- A build at the limit of the line `x=x/1/1…`, which needs about 6 GiB: ignored by default, with its measured cost recorded. It builds and does not run the program.

For this record's own change (VTX-020): the test that holds the table of kinds in section 6.2 equal to the compiler's list passes with the fourteenth kind in both.

## Review
Both reviews were of `29f2ead`, by Claude agents that did not write the record: same-vendor agent reviews, not independent ones.

The specification guardian reported what changes for a user of the language (the list is on pull request #37) and had no objection once eight corrections were made: say under which row the record is accepted; put the specification text and the kind into the change that accepts it, with no interval in which the specification lacks what the record decides; narrow Z4, which promised that every checked program builds; name the amendments to ADR-0006; word Z3 so that O5 holds as written; say what the length is; correct the specification's line on decision authority; and add the question, the priorities of `PILLARS.md` and what would change the decision.

The reviewer agreed with the decision and the number, reran both tables with the same results, found no program denser than 44.65 bytes of code for each byte of source and nothing that grows faster than the source, and requested changes: the memory at the limit was understated, since the program that needs the most memory is not the densest (P2); the argument for the bound left out kept operands and calls, and a bound can be read off the generator, which it supplied (P3); the validation did not cover those cases or the premises (P3); Z4 made no exception for running out of memory (P3); and four small inaccuracies (P4).

All of these are in the revision both then read, `ec4331b`.

At `ec4331b` the guardian had no objection once two more corrections were made: the specification's line on decision authority named a range that took in ADR-0007, which is only proposed, and this record cited a section of GOVERNANCE.md by a name it does not have. The reviewer approved, with suggestions that did not block: one sentence credited it with two rows of the table that are the author's (P3), the table of the bound left out the start of a function (P4), and "every build at the limit" should say "every build measured" (P4). It reran the three deliberate changes of the handoff and the checks. These corrections are in the commit that accepts the record.

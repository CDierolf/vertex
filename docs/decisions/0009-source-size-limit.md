# ADR-0009 — Source size limit
Status: Proposed
Date: 2026-12-09 (proposed)
Authors: Claude (Claude Code; coordinator session, before VTX-010)
Reviewers: none yet
Decision authority (owner or delegated agents): the coordinator, after a specification guardian's report and a reviewer agent's approval of this record (GOVERNANCE.md; `.claude/skills/vertex-rfc/SKILL.md`). The owner is told and may overrule it.
Decision evidence (PR and reviewed SHA): none yet
Supersedes: none

## Context
The code generator of VTX-009 can refuse a program that every earlier stage accepted.
It has two limits, both from the signed 32-bit fields of the x86-64 encodings it uses:

- a function whose frame, 8 bytes for each slot and each value, is larger than 2,147,483,632 bytes (`FrameTooLarge`: more than 268,435,454 slots and values);
- code in which a jump or a call has to reach farther than 2 GiB (`CodeTooLarge`).

The specification says nothing about either.
Section 6.3 has four exit statuses, and none of them fits:

- status 1, "the source program was rejected", is ruled out by O7: `check` and `build` exit 1 for exactly the same sources, and `check` does not lower the program or generate code;
- status 3 is "internal compiler error", and a limit that a correct compiler meets on a valid program is not a compiler error;
- status 2 is for arguments and files.

So today a source file exists that `check` calls a valid v0.1 program and that no status describes when `build` is asked to compile it.
VTX-010, the command-line tool, has to give that case a status, and the specification has to say which.

How large is such a file?
Measured on `e683f82`, optimised build, Rust 1.100.1, with a scratch test that is not in the repository: the code and the largest frame of the densest programs the author could write, against the length of the source.

| Program: `main` with this line repeated | Code bytes per source byte | Slots and values per source byte |
| --- | --- | --- |
| `x=x/1/1…` (126 divisions by a literal) | 44.40 | 0.99 |
| `x=x/x/x…` (126 divisions) | 42.93 | 0.99 |
| `x=1%1%1…` (126 remainders) | 42.45 | 0.99 |
| `x=x/-x/-x…` | 34.38 | 1.00 |
| `b=b&&b&&b…` and the same with `\|\|` | 27.12 | 1.65 |
| `b=!!!…b` (126 operators) | 23.47 | 0.98 |
| `x=x+1+1…` | 20.29 | 0.99 |
| `x=---…x` (126 operators) | 16.69 | 0.98 |
| a call with twelve literal arguments | 11.59 | 0.48 |
| `b=x<x` | 12.17 | 0.67 |
| `x=1` | 7.75 | 0.50 |
| 50,000 functions of `return 0` | 1.49 | none to speak of |

The count of slots and values is an overestimate: it counts every IR instruction as a value.

The reason for the first row: a division is the largest thing the generator emits for one operator, about 72 bytes with its two guards, and an operand cannot be shorter than one byte of source, for which a literal costs 17 bytes of code.
Nothing in the language makes code out of proportion to its source: there is no inlining, no generic code and no repetition construct that the compiler expands, and every instruction of the IR comes from a token of the source.

So about 46 MiB of the densest source reaches 2 GiB of code, and about 155 MiB reaches the largest frame.
The handoff of VTX-009 first said "several gigabytes"; its reviewer measured about 100 MB with a less dense line.

The same scratch test, for the whole compiler from source text to the bytes of the executable, on the densest program:

| Source | Executable | Time | Peak memory of the test process |
| --- | --- | --- | --- |
| 1 MiB | 44 MiB | 0.35 s | 0.39 GiB |
| 4 MiB | 178 MiB | 1.5 s | 1.5 GiB |
| 16 MiB | 711 MiB | 6.1 s | 6.1 GiB |

## Requirements
1. Every source file has a specified outcome for `check` and for `build`, and O7 keeps holding: a file that `check` accepts is not refused by `build` for what it contains.
2. The rule is deterministic and testable: the same file is accepted or rejected by every build of the compiler, and by any other compiler of v0.1.
3. A rejection is a diagnostic in the form of section 6.2, not a crash and not an "internal error" for something that is no defect.
4. Ordinary programs never meet the limit.
5. The rule can be relaxed later without breaking a program.
6. The answer does not depend on how one code generator happens to encode a division.

## Alternatives
1. **Status 3 for a program too large to generate.** No change to the list of statuses. It calls a correct compiler's refusal of a valid program an internal error, tells the user to report a defect that is none, and makes whether a file builds depend on the encodings of this code generator (fails requirements 3 and 6).
2. **A fifth exit status, for `build` only: "the program exceeds a limit of this compiler".** Honest and small. But then "valid v0.1 program" and "can be built" are different sets with a boundary no one can state without the code generator in hand: it moves whenever an instruction's encoding changes. No conformance fixture can sit on it, and a second implementation draws it elsewhere (fails requirements 2 and 6).
3. **Status 1 from `build` alone.** Ruled out by O7 as it stands; changing O7 so that `build` rejects sources that `check` accepts gives up the one promise `check` makes.
4. **Have `check` lower and generate code too, so that both can report it.** Keeps O7 by making `check` a build without output. It costs every `check` the whole pipeline, changes what O7 says `check` does, and still leaves the boundary where the code generator puts it.
5. **Leave it unspecified.** The command-line tool must exit with some status; leaving it open only moves the decision into VTX-010 unrecorded.
6. **A limit on the size of the source file, stated in the specification and small enough that the code generator's limits cannot be reached.** Chosen. It is what ADR-0008 did for nesting: the limit is where every implementation can see it and test it, and the stage that would have failed never meets the case.

## Decision
- **Z1 Limit.** A source file is at most 16,777,216 bytes long (16 MiB). The length is that of the file as given: comments, white space and line breaks count.
- **Z2 Rejection.** A longer file is not a v0.1 program. Both `check` and `build` reject it with status 1.
- **Z3 Diagnostic.** The diagnostic has the kind `source-too-large` and the position 1:1. It is reported in the first phase, before decoding, and it is the only error reported for that file: the compiler need not read or examine the rest of the file.
- **Z4 The code generator's limits.** A compiler of v0.1 must build every program that passes the four phases. In this implementation, the code generator reporting that a frame or the code is too large for a program that passed them is a compiler defect, and `build` exits with status 3.
- **Z5 Direction.** A later version may raise the limit. It does not lower it.

## Rationale
- It is the only alternative that meets all six requirements. The boundary is a number in the specification; both commands see it; a second implementation rejects the same files.
- **Why 16 MiB.** With Z1 the code generator's limits need more than 128 bytes of code, or more than 16 slots and values, for each byte of source. The densest programs measured give 44.4 and 1.65: a margin of 2.9 times on the code and 9.7 times on the frame. A limit of 32 MiB would leave 1.4 times, which one larger encoding could use up; 64 MiB would leave none.
- **Why not smaller.** The largest v0.1 programs that exist are the compiler's own measurements, which are generated: up to 10.1 MB (80,000 functions of eight parameters that call each other, in the measurement of VTX-009). A limit of 4 MiB would refuse them, and a program must be one file in v0.1, so a generator has nowhere else to put its output. 16 MiB is some 400,000 lines of 40 bytes.
- **Why not larger for its own sake.** Starting low is the safe direction (Z5): raising the limit breaks no program, lowering it would. The limit also bounds what a hostile source file can make the compiler do: at the limit the densest program takes about 6 s and 6 GiB. That is a property worth having, though the number was not chosen for it and 6 GiB is not small.
- **A new kind, and not `invalid-token` or `syntax`.** No token and no rule of the grammar is at fault, and a tool that reads the kind should be able to tell "this file is too large" from "this file has an error in it". ADR-0008 kept the list of kinds as it was because its check was a parsing check; this one is not a check of any existing phase.
- **Position 1:1, reported alone.** There is no place in the file that is wrong. 1:1 is what `missing-main` uses for an error that belongs to the file as a whole. Reporting it alone, before decoding, lets the compiler stop reading at the limit; a rule that also required the first invalid byte of a file of any length would make it read all of it.
- **Bytes, not lines or tokens.** The length in bytes is known before any stage runs, needs no definition of its own, and is what the measurements bound.

## Consequences and risks
- The specification gains a second normative number and a fourteenth diagnostic kind. Sections 2.1, 6.2 and 6.3 change, with the text under "Specification text"; the grammar does not.
- A valid v0.1 program of more than 16 MiB, if one exists anywhere, is no longer valid. None is known. This is the one way the decision can break something, and Z5 is the way out.
- The command-line tool can read at most one byte more than the limit, so the size of its input is bounded before any stage runs.
- The code generator keeps its two errors and its typed results. What changes is what a caller does with them: by Z4 they are defects, and the tool reports them with status 3.
- Z4 rests on a property of this implementation that Z1 does not state: at most 128 bytes of code and 16 slots and values for each byte of source. It holds with a margin today, by measurement and by the argument under "Context", and not by a proof over every program. A change to code generation or to lowering can spend the margin. The validation below is there so that such a change fails a test and not a user's build.
- Risk: the densest program is the densest the author found. A denser one within the factor of 2.9 changes nothing; one beyond it would be a defect under Z4, reported with status 3, and the remedy is a smaller encoding or, failing that, a lower limit, which Z5 forbids without a new decision.
- Compiling a file at the limit can take several gigabytes of memory. That is unchanged by this decision, which only bounds it.

## Validation
- A file of exactly 16,777,216 bytes that is a valid program is accepted by `check` and by `build`. One byte more is rejected by both with `source-too-large` at 1:1 and status 1, whatever the extra byte is: valid, an invalid token, or invalid UTF-8.
- A file far beyond the limit is rejected the same way without being read whole.
- These files are generated by the tests, as the nesting tests generate theirs; no fixture of 16 MiB is committed.
- A test of the compiler builds the densest lines of the table and asserts at most 64 bytes of code and 4 slots and values for each byte of source: half the margin on the code, a quarter on the frame. It fails when a change to lowering or code generation has used up half of what Z4 relies on.
- A test builds the densest program at the limit and runs it, under the test harness's resource limits or ignored by default with its measured cost recorded, as the implementation finds practical.
- The behaviour and these tests are VTX-010's to implement. Until it has merged, this record is not implemented and the compiler has no command that could meet the case.

## Specification text
This record does not change `docs/specification/language-v0.1.md` itself.
A test of the compiler (`kinds_match_the_table_in_the_specification_file`) holds the table of kinds in section 6.2 equal to the compiler's own list, so the text and the new kind can only change together.
Once this record is accepted, one change adds the text below and the kind `source-too-large` to the compiler's list, and nothing else; VTX-010 then implements Z2 to Z4.
Between this record's acceptance and that change, the specification lacks what this record decides. That is the order of the work and not a disagreement to report.

The list of decision records at the top gains ADR-0009.

Section 2.1 gains, after the sentence on the byte-order mark:

> A source file is at most 16,777,216 bytes long, which is 16 MiB (Z1).
> The length is that of the file as given: comments, white space and line breaks count.
> A longer file is not a v0.1 program, whatever it contains (Z2); section 6.2 says how it is reported.
> A later version may raise this limit and does not lower it (Z5).

Section 6.2: the table of kinds gains a first row,

> | `source-too-large` | a source file longer than the limit of section 2.1 (Z3) | 1:1 |

the first phase becomes

> 1. decoding: a source file longer than the limit of section 2.1, and in a file within the limit, invalid UTF-8;

and before the sentence that begins "So a stray `@`":

> A file longer than the limit has that one error and no other: the compiler reports `source-too-large` and need not read or examine the rest of the file (Z3).

Section 6.3 gains, after the sentence on a Rust panic:

> A compiler of v0.1 must build every program that passes the four phases: the limit of section 2.1 is there so that no limit of code generation can be met (Z4).
> A code generator that finds such a program too large has met a compiler defect, and `build` exits with status 3.

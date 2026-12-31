# ADR-0005 — Runtime traps and process exit status
Status: Accepted
Date: 2026-12-07 (proposed), 2026-12-08 (accepted)
Authors: Claude (Claude Code; coordinator, VTX-001 primary)
Reviewers: ChatGPT (scoped static review of pull request #3; final disposition at `c4dc513`, no remaining blocking finding)
Decision authority (owner or delegated agents): delegated agents, Claude and ChatGPT (GOVERNANCE.md, "Delegated engineering authority")
Decision evidence (PR and reviewed SHA): proposed in pull request #3, reviewed at `c4dc513`; acceptance is the independent review and merge of pull request #8, at the SHA recorded in that review
Supersedes: none

## Context
`docs/specification/language-v0.1.md` says:

- "Division by zero and i64 minimum divided by -1 trap with a documented nonzero process status."
- "Main return maps to Linux exit status low 8 bits. Runtime traps are distinguishable through a documented diagnostic/status where feasible."

Four things are undecided:

1. **No status and no mechanism is chosen.** "Trap" could mean a hardware fault, a signal, or an ordinary exit.
2. **A status alone cannot distinguish a trap.** `main` may legitimately return any value, so every status 0–255 is also a normal result. Whatever number a trap exits with, `return <that number>` produces the same status.
3. **Remainder is not covered.** The text names only division. `x % 0` and `i64 minimum % -1` are unspecified. On x86-64 the same `idiv` instruction yields both quotient and remainder and faults in both cases.
4. **Stack exhaustion is not mentioned.** Recursion is required, so unbounded recursion is reachable.

Observed on the development host (Linux 7.0.0-43, x86-64) with hand-written static executables, script `docs/handoffs/evidence/VTX-001-elf-probe.py`:

| Program | Result |
| --- | --- |
| `1 / 0` via bare `idiv` | killed by SIGFPE |
| `INT64_MIN / -1` via bare `idiv` | killed by SIGFPE |
| `INT64_MIN % -1` via bare `idiv` | killed by SIGFPE |
| `main` returns -1 | exit status 255 |

## Requirements
- Deterministic, documented behaviour that conformance tests can assert.
- The same source program must behave the same on the later WebAssembly backend (PROJECT.md: shared typed IR).
- No libc and no external runtime in the generated program.

## Alternatives
**A. Hardware fault.** Emit a bare `idiv`; the kernel kills the process with SIGFPE (a shell shows 136).
No generated code at all, and the parent can tell "signalled" from "exited".
But there is no message, division by zero and overflow are indistinguishable, the default SIGFPE action writes a core file where core dumps are enabled, `INT64_MIN % -1` is forced to trap, and the semantics are whatever x86 does (WebAssembly's `i64.rem_s` returns 0 for that case).

**B. Explicit guard, message, ordinary exit.** Generated code tests the divisor before `idiv` and jumps to a small runtime routine that writes one fixed line to standard error and calls `exit_group` with a reserved status.
Portable to any backend, diagnosable, no core files. The status collides with a `main` that returns the same number.

**C. Explicit guard, message, then die by signal** (`ud2` or `kill` of self).
Distinguishable at the wait-status level, but brings back core files and makes test harnesses handle signals.

## Decision
**Alternative B**, in five parts.

- **T1 — Mechanism.** The exit status is the guarantee; the message is best effort. A trap (1) blocks SIGPIPE with `rt_sigprocmask`, (2) makes one `write` of the message line to file descriptor 2 and ignores its result, including a short write, and (3) terminates the process with `exit_group(70)`. Nothing else is written. The status is therefore 70 whether standard error is open, closed, or a pipe whose reader has gone; in the last two cases no message appears. Without step 1 a broken pipe would kill the process with SIGPIPE before it could exit. Two limits apply. The guarantee holds once the `write` returns: the write is blocking, so a trap waits as long as any write to standard error would, for example on a full pipe whose reader has stalled. v0.1 does not switch the descriptor to non-blocking, because that flag belongs to the open file description and would change behaviour for every other process sharing it. The result of `rt_sigprocmask` is also ignored; with the fixed, valid arguments the routine passes it has no documented failure, and if it did fail the program would behave as without step 1.

  **Amended since acceptance**, as a first-row answer, with a specification guardian's report, a reviewer agent's approval and the owner told:
  - in pull request #111, merged as `54e2c4c` on 2026-12-21: ADR-0014's Y1 amends T1's step 1, the status sentence, the reason for step 1 and its limits. A trap blocks SIGPIPE and SIGXFSZ with one `rt_sigprocmask`. Its status is 70 as well under a limit on file size, which, where it applies to standard error, caps how much of the message can be written: at most the part before the limit, and nothing when the write would start at or past it. A third limit says when the status is not specified. T1 as amended, with each changed or added part in square brackets, is ADR-0014's "ADR-0005 T1, as Y1 amends it"; section 5.2 of the specification carries Y1's texts and cites "(T1, Y1)". The generated trap implements Y1 since pull request #115, merged as `fad7ad5` (VTX-028's third step). T1's text above is as it was accepted, and is not edited.

- **T2 — Messages.** `vertex: trap: division by zero` and `vertex: trap: integer overflow in division`, each followed by a newline. No source location in v0.1.
- **T3 — Which operations trap.**

  | Expression | Result |
  | --- | --- |
  | `x / 0` | trap, division by zero |
  | `x % 0` | trap, division by zero |
  | `i64 minimum / -1` | trap, integer overflow in division |
  | `i64 minimum % -1` | `0`, no trap |

  The compiler never evaluates operands at compile time: `1 / 0` compiles and traps when executed, and `9223372036854775807 + 1` compiles and wraps.
- **T4 — Normal exit.** The entry stub calls `main` and passes its result to `exit_group`; the kernel keeps the low 8 bits, so the status is the result modulo 256 (`-1` gives 255).
- **T5 — Stack exhaustion.** Not a Vertex trap in v0.1, and not defined: v0.1 requires no stack check in generated code, so a program that exhausts its stack gets whatever the operating system does when the stack cannot grow. On Linux with a finite stack limit that is usually a SIGSEGV that ends the process, which describes the usual case and guarantees nothing. It is documented as an implementation limit and is not part of the conformance suite. The v0.1 compiler performs no tail-call elimination, so unbounded recursion of any shape uses stack without bound.

The value 70 is the conventional `EX_SOFTWARE` status. An earlier draft proposed 101; it was dropped because a panicking Rust compiler and a failing `cargo test` both exit 101, which would make CI logs ambiguous. Any value outside 0–3, 101 and 126–165 would serve.

## Rationale
- Guards are needed regardless of the choice for `%`, because a bare `idiv` faults on `INT64_MIN % -1`; once guards exist, a message costs one small shared routine.
- `INT64_MIN % -1` is mathematically 0 and representable, so nothing overflows. Returning 0 matches the specification's wording, which names only division, and matches WebAssembly, so both backends agree without extra code on either.
- An ordinary exit keeps the conformance harness simple: it compares a status and a line of text.

## Consequences and risks
- A trap is identified by the pair (status 70, message on standard error). A program whose `main` returns 70 exits with the same status and an empty standard error. Tests must check both.
- The generated program needs `rt_sigprocmask` and `write` system calls, a few message bytes in a read-only mapping, and a guard before every `/` and `%`. No optimisation removes guards in v0.1.
- Trap messages carry no source location; a later ADR can add one.
- The statement on stack exhaustion admits a failure mode the language does not define. A guaranteed stack check belongs with the runtime design (VTX-013).

## Validation
Conformance fixtures, each asserting status and standard error:
`1 / 0`, `1 % 0`, `(-9223372036854775807 - 1) / -1` trap with their messages;
`(-9223372036854775807 - 1) % -1` returns 0;
`false && (1 / 0 == 0)` and `true || (1 / 0 == 0)` do not trap;
`return 70` exits 70 with nothing on standard error; `return -1` exits 255. Each trapping fixture is also run with standard error closed (`2>&-`) and with standard error connected to a pipe whose reader has exited; both must exit 70. The kernel behaviour T1 relies on was observed on the development host with a stand-in process (not generated code): with SIGPIPE blocked, a write to a broken pipe fails and the process exits 70; with SIGPIPE at its default, the same write kills the process with SIGPIPE; a write to a closed descriptor exits 70 either way. The two fixtures must still pass against real compiler output.

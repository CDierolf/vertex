# Engineering handoff — VTX-009, native code generation

Task ID: VTX-009
Primary: Claude implementer agent (Opus)
Reviewer: Claude reviewer agent (same-vendor agent review); approved at `bb2f607`, confirmed at `69dfd80`
Branch: `feat/VTX-009-codegen`
Base SHA: `dd68faf` (`origin/main`)
Head SHA: see `orchestration/tasks/board.json`, field `head_sha` of VTX-009 (the commit that holds the code and tests; this file is committed after it). The implementer's work ends at `b8ea232`; what follows it is the coordinator's.
Status: `done`. Merged as `c29119b` (pull request #33). The board entry was added by the coordinator.

## Scope and acceptance criteria
Board: "Verified IR emits machine code; calling convention and recursive factorial correct."

Asked of this task in its assignment:
- a function from a `Verified` program to the bytes of an ELF executable, with a documented error type, touching no file, and panicking only when a promise of the verifier is broken, with a message naming the promise;
- straightforward code: every slot and value in an RBP-relative cell, no register allocation, no optimisation;
- the traps of ADR-0005, including `minimum / -1` and `minimum % -1`;
- tests written before the code that run what is generated: factorial from source, every positive item of `tests/conformance/README.md`, a differential test of at least 2,000 programs against the IR interpreter, stack alignment, the ELF fields read back, deterministic bytes;
- generation time and output size at three sizes a factor of four apart.

In scope: `compiler/codegen/x86_64/`, `compiler/codegen/elf/`, this file.
Out of scope: the command-line tool and the negative conformance cases (VTX-010); the IR, lowering and the interpreter (VTX-008, VTX-018); the board.

## Specification and ADR references
- `docs/architecture/compiler.md`, "x86-64 and ELF" and "Bootstrap implementation contract": System V AMD64 integer convention, 16-byte alignment at CALL, stack arguments in order with padding above the last, RBP-relative cells, checked 32-bit displacements, a frame rounded to 16, caller-saved scratch registers only, callee copies parameters to slots, no red zone, a start stub, ELF64 ET_EXEC with no writable and executable mapping.
- ADR-0005 (`docs/decisions/0005-runtime-traps-and-exit-status.md`): T1 mechanism (block SIGPIPE, one `write` to fd 2, `exit_group(70)`), T2 messages, T3 which operations trap, T4 normal exit, T5 stack exhaustion undefined.
- Specification sections 5.1 (left to right, no evaluation at compile time), 5.2, 5.3 (exit status is the low 8 bits), 5.4, 6.3.
- VTX-008 handoff decisions 1–8 (values do not leave their block, dense value names, parameters are the first slots, `Program::entry`, `Verified`, unreachable blocks allowed).
- VTX-018 handoff, limitations 2, 4 and 5; VTX-005 handoff, follow-ups for VTX-009.
- `tests/conformance/README.md`.

## Implementation and files changed
| File | Contents |
| --- | --- |
| `compiler/codegen/x86_64/mod.rs` | Module documentation of the generated code; the VTX-005 encoder, unchanged |
| `compiler/codegen/x86_64/instructions.rs` | New encodings: load and store at `[rbp + disp32]`, `imul`, `cqo`, `idiv`, `neg`, `test`, `test r, imm32`, `setcc`, `movzx`, `add`/`sub r, imm32`, `lea r, [rip + label]`, raw data |
| `compiler/codegen/x86_64/frame.rs` | `Frame`: the cell of each slot and value, the frame size, where each parameter arrives, the bytes a caller pushes |
| `compiler/codegen/x86_64/generate/mod.rs` | `generate`, `Code`, `CodegenError`, and the test-only `generate_checking_alignment` |
| `compiler/codegen/x86_64/generate/function.rs` | Prologue, instructions, operations, guarded division and remainder, calls, terminators |
| `compiler/codegen/x86_64/generate/runtime.rs` | Start code, trap routines, messages and the signal set |
| `compiler/codegen/x86_64/golden.rs`, `limits.rs`, `measure.rs` | Tests: four whole listings by hand, the largest frame, the ignored measurement |
| `compiler/codegen/elf/mod.rs` | `executable` and `ExecutableError`; `write_executable`, unchanged |
| `compiler/codegen/elf/end_to_end/` | Tests that build and run executables, and their harness |

### The interface
```rust
// compiler/codegen/x86_64
pub fn generate(program: Verified<'_>) -> Result<Code, CodegenError>;
pub struct Code { pub bytes: Vec<u8>, pub entry: usize, pub functions: Vec<usize> }
pub enum CodegenError { FrameTooLarge { function: FunctionId }, CodeTooLarge }

// compiler/codegen/elf
pub fn executable(program: Verified<'_>) -> Result<Vec<u8>, ExecutableError>;
pub enum ExecutableError { Code(CodegenError), Layout(ElfError) }
```
Both implement `Display` and `Error`. Neither touches a file. VTX-010 calls `elf::executable` on the `Verified` program and writes the bytes.

### What the code looks like
`and rsp, -16; call <entry>; mov rdi, rax; exit_group`, then each function in program order, then the trap routines and their data. A function is `push rbp; mov rbp, rsp; sub rsp, <frame>`, each parameter copied to its slot, then its blocks in order. Each IR instruction loads its operands from their cells into RAX and RCX, computes, and stores the result to its own cell. Division and remainder test the divisor first; `idiv` never faults. The factorial example becomes 563 bytes of code and a 739-byte file.

## Decisions (accepted vs proposed)
Accepted before this task: the architecture contract and ADR-0005 items listed above; VTX-008's decisions 1–8; `Verified` as the input.

Proposed here, for the reviewer to rule on:

1. **Two functions and two error types.** `x86_64::generate` gives code that can sit at any address; `elf::executable` wraps it. The wrapper is in `elf` because `elf` comes after `x86_64` in the pipeline; `x86_64` does not use `elf`.
2. **The only errors are sizes.** `FrameTooLarge` names the first function whose cells exceed 2,147,483,632 bytes (268,435,454 cells), the largest multiple of 16 that a signed 32-bit displacement reaches. `CodeTooLarge` is a jump or call farther than 2 GiB. Every other failure is a panic naming a broken verifier promise, or for labels "code generation makes each of its labels on one encoder and binds it once".
3. **Frame layout:** slot `k` at `rbp - 8(k+1)`, value `v` at `rbp - 8(slots + v + 1)`, the total rounded up to 16.
4. **One instruction form each:** always `disp32` for cells and `imm64` (`movabs`) for constants, even when shorter forms exist. The code is about three times larger than it needs to be (322 bytes for `x = x * 3 + x / 7 - x % 5`), every instruction has a fixed length, and the hand listings stay readable.
5. **Comparisons** are `cmp; setcc al; movzx rax, al`. `!` is `test; sete; movzx`. A branch takes any value other than 0 as true; a `Bool` is always 0 or 1, so this is the same.
6. **Remainder by -1 gives 0 without dividing, for every dividend**, not only the least. It is the correct remainder for all of them, and it is one guard shared with division.
7. **The guards' order** is divisor 0, then divisor -1; so `minimum / 0` reports division by zero.
8. **One trap routine.** Each trap's entry loads the message address into R8 and its length into R9 and jumps to the routine, which does `rt_sigprocmask(SIG_BLOCK, {SIGPIPE}, NULL, 8)`, `write(2, R8, R9)`, `exit_group(70)` and ignores both results.
9. **Messages and the signal set are in the one R+X segment**, after the code. There is no data segment and nothing writable but the stack.
10. **Every block ends in its own jump**, even to the block that follows. **Unreachable blocks are emitted** like the others (VTX-008 decision 8). No optimisation.
11. **Stack arguments** are pushed from the last to the first through RAX, after `sub rsp, 8` when their number is odd, and taken back with one `add rsp`. The callee reads parameter `k ≥ 6` at `rbp + 16 + 8(k - 6)`.
12. **`Code::functions`** gives the offset of each function. Tests use it to read the frame sizes back from the emitted prologues.
13. **A test-only variant**, `generate_checking_alignment`, puts `test rsp, 15; jne misaligned` before every CALL. It does not change the stack.

## Exact test commands and observed results
Host: Linux 7.0.0-43, x86-64, 22 cores, Rust 1.100.1. Every command ran through `orchestration/capped` with `CARGO_TARGET_DIR` set outside the worktree. The results are at `f324b35`.

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --locked` | compiler: `365 passed; 0 failed; 1 ignored` in 5.59 s; command line: `3 passed` (303 + 3 before this task). After `main` with VTX-019 was merged in: see the pull request for the count at its head |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | exit 0 |
| `/usr/bin/python3 -I orchestration/check_board.py` | `Validated 19 tasks; dependency graph is acyclic.` |

63 tests are added. The ignored one is the measurement.

### Expected values written before the implementation
Commit `9df6489` holds the tests and no code; it did not compile. Every expected value in it was written then and was not changed after the code ran: the bytes of every new encoding, the four whole listings in `golden.rs` (a program returning 7, division and remainder, comparisons and branches, a call with seven arguments into an entry that is function 1), the frame sizes and limits, each exit status and message, the ELF fields, and the frame sizes read back in the alignment test.

What changed after the code ran, all in tests: the differential test went from 2,400 programs to 8,000 and its floors were set from the first run; the harness gained a time limit per run and a test of itself; and later `053f509` added the stack-argument loop test after a mutation survived (below). Everything else was `cargo fmt` and two clippy fixes.

### Running executables
`compiler/codegen/elf/end_to_end/` lowers source through the front end, verifies, calls `elf::executable`, writes the image to a fresh directory under `std::env::temp_dir()` (mode 0700, removed afterwards), runs it, and waits at most 10 s before killing and reaping it. At most 4 executables run at once across all tests. No temporary directory or process was left after any run.

- **Conformance** (17): every positive item of the conformance README — factorial 120, precedence 14, signed arithmetic, loops with mutable locals, every way through an `if` chain, nested calls, recursion, more than six parameters (6 to 9, and 12, 13, 20, 41 and 64 parameters, each one checked by the callee; Bools on the stack; a call inside an argument), short circuit avoiding a trap, 20 division and remainder edges, wrapping, negative low bytes, shadowing — plus recursion 10,000 deep, beyond what the interpreter follows, and four million calls with a stack argument in one loop.
- **Traps** (6): both messages and status 70; `minimum % -1` is 0; operands that are not constants; the first operand that traps decides the message; standard error closed exits 70; standard error a pipe whose reader has gone exits 70; and a control program without the mask doing the same write is killed by SIGPIPE.
- **Shapes** (4): IR that lowering does not produce: an unreachable block, a branch whose two ways are one block, values named out of order, a jump back to block 0 with a store to a parameter, with the entry not function 0.
- **Alignment** (3): an instrumented program of callers and callees with 0 to 9 parameters, both parities of stack arguments, and recursion, exits 195 without reporting. A negative control patches the start code's `and rsp, -16` to `push rax` and must report the misaligned call. The frame sizes read from the prologues must be `[16, 16, 32, 32, 48, 48, 64, 80, 16]`.
- **Layout** (3): every ELF header and program header field of the factorial executable; the image is the header followed by the code; the same source gives the same bytes.
- **Harness** (1): a program that loops forever is killed at 200 ms and reaped; unbounded recursion ends.

### Differential test
A generator writes programs the checker accepts: up to four functions with up to 9 parameters, `let`, assignment, `if` chains, counted loops, calls, `&&` and `||`, and literals near the edges. `main` returns its result folded so that every byte of the 64 bits reaches the exit status. Each program is lowered, verified, run by the IR interpreter (1,000,000 steps), built, and run; exit status and standard error must match. Every fourth program is also built with the alignment check, and every frame size must be a multiple of 16.

At 8,000 programs, seed `0x0009_C0DE_5EED_0042`, 4 worker threads, about 5 s:
`returned: 5227, by_zero: 2727, overflow: 46, unfinished: 0, compared: 8000, checked_alignment: 2000, stack_calls: 44343, padded_calls: 30000, functions: 31968, instructions: 3125501`.
The test fails if these fall below floors (7,000 compared, 4,000 returned, 2,000 divided by zero, 25 overflowed, 1,750 checked, 30,000 calls with stack arguments, 20,000 padded).

### Mutation check
29 single changes to `frame.rs`, `generate/mod.rs`, `generate/function.rs` and `generate/runtime.rs` at `5593d83`, each run against the tests that execute programs (names containing `end_to_end`), with the file restored by git after each. `orchestration/mutate.py` refuses a worktree that is on a branch and this task may not make another worktree, so a short script with the same classification ran each through `orchestration/capped`; the script is not in the repository.

27 were caught. The other two:

| Change | Outcome |
| --- | --- |
| RDX and RCX swapped in the argument registers | Caller and callee use the same table, so no generated program can see it. Caught by the frame unit test and the call listing in `golden.rs` |
| The caller does not take back what it pushed | Missed by every executing test: frames restore RSP on return, and the area is a multiple of 16. `053f509` adds the four-million-call loop, which then fails; `golden.rs` also catches it |

Caught: frame rounded to 8; padding missing or added for the wrong parity; seventh argument at `rbp + 8`; values overlapping slots; arguments pushed in the wrong order; stack parameter read 8 too high; RSP not restored; remainder by -1 giving 1 or dividing anyway; overflow guard comparing with MAX; zero guard inverted; the two traps swapped; `!`, `<=`, `>=`, `-` and the branch inverted or wrong; a comparison not widened; start code not aligning; SIGPIPE missing from the set; SIG_UNBLOCK; status 71; message to standard output or without its newline; the alignment check testing 8 bytes; the entry taken as function 0.

### A second mutation run, by a separate agent
A mutation agent (Sonnet) that did not write the code read the implementation files and wrote 68 changes of its own, aimed past the 29 above: the prefix and register fields of each new encoding, each condition code, the cells at the edges of a frame, each argument register, the offsets of stack parameters, the guards of division, the terminators, each system call number and argument, and the entry point. Run with `orchestration/mutate.py` at `8a31500` against the tests of `codegen::`: 64 caught, 4 survived, none failing to apply or compile.

| Survivor | Judgement |
| --- | --- |
| `padding() != 0` as `> 0` | Equivalent: the padding is 0 or 8 |
| `call_area() != 0` as `> 0` | Equivalent: the area is never negative |
| `set_if` gives the prefix from register 5 on, not from 4 | A real gap in the encoder's test, which had RDI and none of RSP, RBP, RSI. No generated program could see it: the generator uses `set_if` on RAX only. `c142e10` adds the three registers, and the change is then caught (checked by the coordinator) |
| `executable` passes entry 0 to the ELF writer | Equivalent as the code stands: the start code is emitted first, so `Code::entry` is always 0, and `golden.rs` asserts that. It would matter only if the start code moved; no test was added |

The agent also named three things it did not check and that looked worth a look to it: the documented claim about where incoming stack arguments lie relative to the frame for a function with many parameters and few values; whether a very large call area could overflow the 32-bit immediate (the coordinator's reading: no, the stack arguments are at most the cells of the callee's frame, which is checked, and 8 more still fits); and that a failed `rt_sigprocmask` is silent, which is ADR-0005 T1 as written.

### A second computation from the specification, by a separate agent
A prober agent (Sonnet) that read the specification, the decision records, the conformance list and the examples, and no file under `compiler/codegen/` or `compiler/ir/` and no test, wrote 155 source programs with the exit status and standard error each must give, computed by hand and saved before anything was built. A driver outside the tree then built each through the public pipeline at `8a31500` and ran it. **155 of 155 agree; none was rejected by the front end.**

It changed one expectation after the run, an error in its own arithmetic (a nested call computed as 209 where the specification gives 195), and added a retry for "text file busy" to its driver, which the harness in this tree already has.

Covered: the low byte of results (255, 256, 257, negatives, the greatest and least integers); wrapping arithmetic, with loops that wrap to 0 after exactly 64 doublings; division and remainder with every combination of signs; the least integer divided by -1 (trap) and its remainder by -1 (0); division and remainder by zero; which of two trapping operands or arguments traps first, up to a call with 8 arguments; short circuit with traps on either side; a trap in code that must not run, and in the third turn of a loop; comparisons of negative numbers and at the boundaries; immediates around 2^31 and 2^32; functions of 0, 1, 6, 7, 8, 9, 10 and 12 parameters with Bool and Int mixed on the stack; recursion (factorial, Fibonacci, Ackermann, mutual, 5,000 and 20,000 deep); loops with early returns; shadowing; every arm of `else if` chains.

Not covered by it: stack exhaustion; a closed or broken standard error (the tests here cover both); nesting near the limit of 128; more than 12 parameters; frames of hundreds of locals; anything through the command-line tool.

### Disassembler cross-check (manual, not a committed test)
GNU objdump decodes all 36 hand-derived byte sequences of the encoder tests as the intended instructions, and the factorial executable as the intended program. `readelf -h -l` agrees with the layout test: EXEC, x86-64, entry `0x4000b0`, one R E LOAD of the whole file, GNU_STACK RW, no PT_INTERP, no sections.

### Measurements
`cargo test --release -p vertex-compiler --lib measure_generation -- --ignored --nocapture`. Only `generate` is timed; best of five; two runs agreed within about 10%.

| Shape | n | IR instructions | Bytes | Time | ns per IR instruction |
| --- | --- | --- | --- | --- | --- |
| one function, `n` lines `x = x * 3 + x / 7 - x % 5` | 5,000 | 60,004 | 1,610,317 | 0.62 ms | 10 |
| | 20,000 | 240,004 | 6,440,317 | 3.0 ms | 12 |
| | 80,000 | 960,004 | 25,760,317 | 14.1 ms | 14 |
| `n` functions of 8 parameters, each calling the one before | 5,000 | 60,002 | 1,615,307 | 1.1 ms | 19 |
| | 20,000 | 240,002 | 6,460,307 | 7.0 ms | 29 |
| | 80,000 | 960,002 | 25,840,307 | 29.2 ms | 30 |
| one function, `n` statements `if .. else ..` | 5,000 | 70,004 | 1,155,317 | 0.66 ms | 9 |
| | 20,000 | 280,004 | 4,620,317 | 3.7 ms | 13 |
| | 80,000 | 1,120,004 | 18,480,317 | 14.8 ms | 13 |

Size is exactly linear: 322, 323 and 231 bytes for each line, function or statement plus a fixed 317 or so. Time per IR instruction rises by about 1.4 from 5,000 to 20,000 and is flat from 20,000 to 80,000; quadratic work would rise by 4 at each step. That the rise is the output leaving the processor's caches is a guess, not measured. Peak memory was not measured.

## Skipped tests and why
On anything but Linux x86-64 the tests that execute programs are ignored with "requires Linux x86-64 to execute the emitted ELF", and `end_to_end` is compiled only on Unix. They ran here. CI was not seen.

## Correctness/security review notes
- No `unsafe`. `generate` and `executable` read only the program and touch no file. The tests write only inside their own directory.
- The executable has one R+X segment and a non-executable stack; nothing is writable and executable.
- The generated code writes only RAX, RCX, RDX, RSI, RDI and R8–R10, plus RSP and RBP, which every function restores. It stores nothing below RSP.
- `idiv` cannot fault: zero and `-1` are tested before it.
- The trap routine ignores the results of `rt_sigprocmask` and `write` (T1). The closed and broken-pipe tests show status 70; the control test shows the mask is what prevents death by SIGPIPE, with the disposition the child inherits from `std::process::Command`.
- The panics are a call with the wrong number of arguments, a slot, value, block or function the program does not have, a parameter without a slot, and a label error. Each message names the promise; none is reachable through `verify`.
- Work and output are linear in the number of IR instructions: each emits a bounded number of bytes and each fixup is resolved once.

## Known limitations and outstanding questions
1. **Gap in the specification: what the compiler does when a program is too large for code generation.** Section 6.3 has no status for an implementation limit. A function needs more than 268 million slots and values, or the code more than 2 GiB. That is less source than this handoff first said ("several gigabytes"): the reviewer measured 21.5 bytes of code for each byte of a source line of 100 divisions, so about 100 MB of source reaches 2 GiB of code and about 0.5 GB reaches the largest frame. It is far from any program written by hand, but `generate` must still say something. Options: (a) status 3, internal compiler error; (b) status 1 with a new diagnostic kind for implementation limits, which changes the specification; (c) leave it unspecified. Code generation returns the error and decides nothing. VTX-010 or the specification must choose; `FrameTooLarge` names the function so a source range can be given.
2. **`CodeTooLarge` and `ExecutableError::Layout` were never produced by a test.** They need more than 2 GiB of code. Their mapping was checked only by reading.
3. **No stack probe.** A frame larger than the guard gap below the stack is allocated with one `sub rsp`. The first touch of every cell is a store, and the only other mappings are the read-only code and the vDSO, so a store outside the stack should fault, but this was not tested. The largest-frame test generates such a frame and does not run it. Stack exhaustion is undefined (T5).
4. **The temporary directory must allow execution.** On a `noexec` temporary directory the executing tests fail rather than skip (VTX-005 follow-up). The closed-standard-error test needs `/bin/sh`.
5. **The stack-argument loop test relies on the stack limit** being below 64 MiB. With an unlimited stack that test would pass even with the defect; `golden.rs` would still catch it.
6. **Alignment is checked by instrumentation** on one hand-written program and on 2,000 of the random ones, plus the frame sizes of all 8,000.
7. From VTX-018: limitation 2 (block order) costs a jump per `if` and is not optimised; limitation 4 is respected by comparing only finished runs and testing deep recursion natively; limitation 5 by comparing exit status and standard error together. From VTX-005: the remaining ELF fields are asserted; there is one encoder per program; the instruction subset is extended.

## Review findings and resolution
### Reviewer agent: same-vendor agent review of `bb2f607`
A Claude reviewer agent (Opus) with a fresh context that wrote none of this reviewed `bb2f607` in its own copy. It is a same-vendor agent review, not an independent one. Verdict: **approved, with two suggestions that do not block**.

What it ran: `orchestration/checks.sh` (all six pass; 384 compiler tests, 1 ignored, 3 command-line); the new encodings derived by hand from the Intel rules and compared with objdump on a program of nine arguments, with stack alignment derived from the emitted bytes; 12 probes of its own, all passing (dozens of parameters, a chain of 30 calls with every parity of stack arguments, calls nested 40 deep in arguments, 600 and 5,000 locals, nesting 110 deep, every operator and comparison over 18 edge values with all traps, hand-built IR that lowering does not produce, the largest legal frame generated and run with an unlimited stack); the differential tally, which it reproduced exactly; the measurements (byte counts identical, times within about 30%); and 7 mutations: five of its own and two of the author's survivors again. It checked that the expected values of `9df6489` were not changed afterwards, and the scope.

It accepted all thirteen proposed decisions, two with a note: the long instruction forms (decision 4) make `CodeTooLarge` reachable sooner; a separate read-only segment for the messages (decision 9) would be later hardening and is not required by ADR-0005 or the architecture. It found the gap in the specification real, and leaving the exit status to VTX-010 and the specification's change procedure correct: by O7 status 1 is ruled out for a failure `check` cannot see, and status 3 is defined as an internal error, which a size limit is not.

| Severity | Finding | Disposition |
| --- | --- | --- |
| P3 | No committed test passed more than three arguments on the stack. Two mutations of its own survived: arguments beyond the ninth never pushed, and parameters from the tenth on read 8 bytes too high. The code is right: its probe with 12 to 65 parameters passes | Confirmed. `15dd9a1` extends the conformance test to 12, 13, 20, 41 and 64 parameters. Both mutations were then made again by the coordinator and both fail that test |
| P3 | The handoff said a program too large to generate needs "source of several gigabytes"; measured, about 100 MB reaches 2 GiB of code | Confirmed. Limitation 1 is corrected. The decision for VTX-010 is less remote than it read |

Its third surviving mutation is limitation 2 (`CodeTooLarge` is never produced by a test). It could not verify the author's first mutation script, the list of 68 or the prober's 155 programs, none of which is in the repository.

### Confirmation and merge
The same reviewer confirmed `69dfd80`: its two mutations are caught by the extended test (2 caught, 0 survived), limitation 1 matches its measurement, this record is faithful, the six checks pass and CI passed both jobs on that head (run 48331865973). It asked for two corrections to this file, both made after the merge: the reviewer line at the top, and that its seven mutations were five of its own and two of the author's survivors run again. Merged by the coordinator session at `69dfd80`, squashed, as `c29119b`.

## Next ready tasks and blockers
- VTX-010 (command-line integration) can call `elf::executable`: this, VTX-018 and VTX-019 are merged. The exit status for `ExecutableError` (limitation 1) is decided by ADR-0009: status 3, with a limit on the size of the source that keeps the case from arising.

## Owner approval if applicable
Not required for the code: no foundational semantics are changed. Limitation 1, if answered by changing section 6.3, goes through the specification's change procedure.

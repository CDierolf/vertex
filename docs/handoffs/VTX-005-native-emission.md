# Engineering handoff — VTX-005

Task ID: VTX-005
Primary: ChatGPT
Reviewer: Claude
Branch: `feat/VTX-005-native-emission`
Base SHA: `40394fb8ed813121c47a50163a34a8b642998ab6`
Implementation SHA: `581eeb400fde54b56c621fe1dd5bc9a1b1b79250` (later metadata commit is not included in this hash)
Status: done; independently approved and merged.

## Scope and acceptance criteria
Pure x86-64 encoder and ELF writer; known-byte tests, relative label fixup range and error cases, ELF header/permission/entry bounds, and an executable smoke case returning 120. Only VTX-005 module directories and own metadata changed.

## Specification and ADR references
`docs/architecture/compiler.md`, Bootstrap implementation contract, accepted VTX-002; specification §5.3.

## Implementation
- Encoder has typed 64-bit registers, MOV immediate/register, ADD, SUB, CMP, PUSH/POP, stack alignment, RET, SYSCALL, CALL/JMP/Jcc rel32 and bind-once labels. REX bits and signed 32-bit displacements are tested.
- ELF writer emits little-endian ET_EXEC with fixed base 0x400000, one R/X PT_LOAD, R/W non-executable PT_GNU_STACK, no sections, no dynamic linker. Entry offset is relative to supplied code; checked offsets and address arithmetic.
- Test-only Linux x86-64 executable fixture uses entry code calling a constant-return main. No external assembler or linker. Determinism, metadata, errors and native exit are tested.

## Decisions and limitations
Labels are local to an encoder instance and must not be transferred between instances. VTX-009 will extend the instruction subset for stack slots, multiplication/division, traps, full ABI and IR lowering. This task does not implement the compiler driver or factorial, nor does the ELF writer validate arbitrary instruction semantics. No PIE/ASLR claim.

## Exact observed results
A separate Python struct-packed reference ELF (not output from the Rust implementation) was inspected by `readelf -h -l` and executed on local Linux x86-64: ET_EXEC, entry 0x4000b0, one R/E load segment, RW GNU_STACK, exit 120, empty stdout/stderr. This validates the reference layout and smoke byte sequence, not Rust execution.

CI run [48208562814](https://github.com/CDierolf/vertex/actions/runs/48208562814) passed format, clippy, tests, docs and board at the implementation SHA above. CI logs show 79 compiler tests, 3 CLI tests and `native_smoke_returns_120 ... ok`. The previous run failed only at rustfmt; formatter changes were applied and retested. Final reviewed head `cdcb9b7f585427a9602c4dc6d00096d08431794a` also passed both jobs in [48208669191](https://github.com/CDierolf/vertex/actions/runs/48208669191).

## Skipped tests and why
No Rust toolchain on local PATH; cargo format/lint/test/docs have not been executed locally. CI must run them; do not treat the Python reference fixture as proof that the Rust code compiles.

## Correctness/security review notes
No unsafe Rust, no filesystem operations outside the test module, no writable/executable load segment. Test output is exclusively created with create_new and removed by a scoped cleanup guard. Review checked relative displacements, permissions, entry bounds and exact instruction bytes.

## Review findings and resolution
Claude [independently approved PR #16](https://github.com/CDierolf/vertex/pull/16#issuecomment-7537800414) on the final head, reran format, lint, tests, docs and board checks, inspected actual ELF and instruction disassembly, and reported two native probes returning 120 (including a recursive function). Claude merged as `aacd21df0fdd5e6390d7b2b14a711541c85ffa07`. No blocking findings.

Nonblocking follow-ups for VTX-009: assert remaining ELF header fields; preserve single-encoder label ownership or enforce instance identity if multiple encoders are used; restore module documentation for both task owners; native smoke requires an executable temporary directory (noexec mounts cannot run it); extend the instruction subset for lowering.

## Next ready tasks and blockers
VTX-009 depends on VTX-005 plus VTX-008. VTX-006 was subsequently merged as #19.

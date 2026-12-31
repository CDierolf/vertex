//! The code every program has besides its functions: the start code
//! (specification section 5.3, ADR-0005 T4) and the trap routines with the
//! bytes they read (section 5.2, ADR-0005 T1 and T2).

use super::super::Reg;
use super::{Generator, labelled};

/// Linux x86-64 system call numbers.
const SYS_WRITE: i64 = 1;
const SYS_RT_SIGPROCMASK: i64 = 14;
const SYS_EXIT_GROUP: i64 = 231;

/// `how` for `rt_sigprocmask`: add the set to the blocked signals.
const SIG_BLOCK: i64 = 0;
/// The kernel's signal set is 64 bits on x86-64.
const SIGNAL_SET_BYTES: i64 = 8;
/// SIGPIPE on Linux x86-64, which a write to a pipe or socket with no
/// reader raises.
const SIGPIPE: u32 = 13;
/// SIGXFSZ on Linux x86-64, which a write to a regular file that starts at
/// or past the limit on file size raises.
const SIGXFSZ: u32 = 25;
/// The set a trap blocks (section 5.2, step 1; ADR-0005 T1 as ADR-0014 Y1
/// amends it): SIGPIPE and SIGXFSZ, signal n at bit n - 1.
const BLOCKED_SIGNALS: u64 = (1 << (SIGPIPE - 1)) | (1 << (SIGXFSZ - 1));

const STANDARD_ERROR: i64 = 2;
/// The status of every trap (ADR-0005 T1).
const TRAP_STATUS: i64 = 70;

const BY_ZERO: &[u8] = b"vertex: trap: division by zero\n";
const OVERFLOW: &[u8] = b"vertex: trap: integer overflow in division\n";
/// Written by the alignment check of the tests only.
const MISALIGNED: &[u8] = b"vertex: test: stack misaligned at a call\n";

impl Generator<'_> {
    /// `and rsp, -16; call <entry>; mov rdi, rax; mov rax, 231; syscall`:
    /// the entry function's result goes to `exit_group`, which keeps its low
    /// 8 bits.
    pub(super) fn start(&mut self) {
        self.encoder.align_stack();
        self.call_label(self.function_label(self.program.entry));
        let e = &mut self.encoder;
        e.mov(Reg::Rdi, Reg::Rax);
        e.mov_imm64(Reg::Rax, SYS_EXIT_GROUP);
        e.syscall();
    }

    /// One entry for each message, which puts the message's address in R8
    /// and its length in R9 and jumps to the routine they share; the
    /// routine; then the messages and the signal set, which only the
    /// routine reads. The routine:
    ///
    /// 1. blocks SIGPIPE and SIGXFSZ with one `rt_sigprocmask` and ignores
    ///    the result;
    /// 2. makes one `write` of the message to descriptor 2 and ignores the
    ///    result;
    /// 3. ends the process with `exit_group(70)`, which does not return.
    ///
    /// A system call keeps every register but RAX, RCX and R11, so R8 and
    /// R9 survive the first.
    pub(super) fn trap_routines(&mut self) {
        let e = &mut self.encoder;
        let routine = e.label();
        let by_zero = e.label();
        let overflow = e.label();
        let signal_set = e.label();
        let entries = [
            (self.traps.division_by_zero, by_zero, BY_ZERO),
            (self.traps.division_overflow, overflow, OVERFLOW),
        ];
        for (entry, message, text) in entries {
            labelled(e.bind(entry));
            labelled(e.lea_rip(Reg::R8, message));
            e.mov_imm64(Reg::R9, length(text));
            labelled(e.jump(routine));
        }
        labelled(e.bind(routine));
        e.mov_imm64(Reg::Rax, SYS_RT_SIGPROCMASK);
        e.mov_imm64(Reg::Rdi, SIG_BLOCK);
        labelled(e.lea_rip(Reg::Rsi, signal_set));
        e.mov_imm64(Reg::Rdx, 0);
        e.mov_imm64(Reg::R10, SIGNAL_SET_BYTES);
        e.syscall();
        e.mov_imm64(Reg::Rax, SYS_WRITE);
        e.mov_imm64(Reg::Rdi, STANDARD_ERROR);
        e.mov(Reg::Rsi, Reg::R8);
        e.mov(Reg::Rdx, Reg::R9);
        e.syscall();
        e.mov_imm64(Reg::Rax, SYS_EXIT_GROUP);
        e.mov_imm64(Reg::Rdi, TRAP_STATUS);
        e.syscall();
        let misaligned = self.traps.misaligned.map(|entry| {
            let message = e.label();
            labelled(e.bind(entry));
            labelled(e.lea_rip(Reg::R8, message));
            e.mov_imm64(Reg::R9, length(MISALIGNED));
            labelled(e.jump(routine));
            message
        });
        for (message, text) in [(by_zero, BY_ZERO), (overflow, OVERFLOW)] {
            labelled(e.bind(message));
            e.data(text);
        }
        labelled(e.bind(signal_set));
        e.data(&BLOCKED_SIGNALS.to_le_bytes());
        if let Some(message) = misaligned {
            labelled(e.bind(message));
            e.data(MISALIGNED);
        }
    }
}

/// The length of a message, which is a constant of a few dozen bytes.
fn length(text: &[u8]) -> i64 {
    i64::try_from(text.len()).expect("a message of a few dozen bytes")
}

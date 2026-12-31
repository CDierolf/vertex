//! The traps of ADR-0005 and specification section 5.2, run: the status,
//! the one line on standard error, and the status again with standard
//! error closed and with standard error a pipe that nobody reads. With
//! standard error a file under a limit on file size: `trap_file_size`.

use super::{
    BY_ZERO, OVERFLOW, Stderr, TRAP_STATUS, assert_main, assert_program, built, run, run_with,
};
use crate::codegen::elf::write_executable;
use crate::codegen::x86_64::{Encoder, Reg};

const MIN: &str = "(-9223372036854775807 - 1)";

/// The fixtures of the ADR's validation section that trap, each with its
/// message.
pub(super) fn trapping() -> [(String, &'static str); 3] {
    [
        ("return 1 / 0".to_owned(), BY_ZERO),
        ("return 1 % 0".to_owned(), BY_ZERO),
        (format!("return {MIN} / -1"), OVERFLOW),
    ]
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn division_and_remainder_by_zero_and_the_overflow_trap() {
    for (body, message) in trapping() {
        assert_main(&body, TRAP_STATUS, message);
    }
    assert_main(&format!("return {MIN} % -1"), 0, "");
    assert_main(&format!("return {MIN} / 1"), 0, "");
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn a_trap_with_operands_that_are_not_constants() {
    let divide = |a: &str, b: &str| {
        format!(
            "fn divide(a: i64, b: i64) -> i64 {{ return a / b }}
             fn remainder(a: i64, b: i64) -> i64 {{ return a % b }}
             fn main() -> i64 {{ return divide({a}, {b}) + remainder({a}, {b}) }}"
        )
    };
    assert_program(&divide("7", "0"), TRAP_STATUS, BY_ZERO);
    assert_program(&divide(MIN, "-1"), TRAP_STATUS, OVERFLOW);
    // -7 / 2 + -7 % 2 = -3 + -1.
    assert_program(&divide("-7", "2"), 252, "");
    // Deep in a recursion, with an argument on the stack.
    let deep = "fn down(n: i64, a: i64, b: i64, c: i64, d: i64, e: i64, divisor: i64) -> i64 {
            if n == 0 { return 1 / divisor }
            return down(n - 1, a, b, c, d, e, divisor)
        }
        fn main() -> i64 { return down(30, 1, 2, 3, 4, 5, 0) }";
    assert_program(deep, TRAP_STATUS, BY_ZERO);
    let statement = "fn fail() -> i64 { return 1 % 0 }
        fn main() -> i64 { fail(); return 0 }";
    assert_program(statement, TRAP_STATUS, BY_ZERO);
}

/// Operands run from left to right, so the trap that happens is the one in
/// the first operand that traps.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn the_first_operand_that_traps_decides_the_message() {
    let overflow = format!("{MIN} / -1");
    assert_main(&format!("return 1 / 0 + {overflow}"), TRAP_STATUS, BY_ZERO);
    assert_main(&format!("return {overflow} + 1 / 0"), TRAP_STATUS, OVERFLOW);
    let call = |arguments: &str| {
        format!(
            "fn second(a: i64, b: i64) -> i64 {{ return b }}
             fn main() -> i64 {{ return second({arguments}) }}"
        )
    };
    assert_program(&call(&format!("1 % 0, {overflow}")), TRAP_STATUS, BY_ZERO);
    assert_program(&call(&format!("{overflow}, 1 % 0")), TRAP_STATUS, OVERFLOW);
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn a_trap_exits_70_with_standard_error_closed() {
    for (body, _) in trapping() {
        let source = format!("fn main() -> i64 {{\n{body}\n}}");
        run_with(&built(&source), Stderr::Closed).assert_exits(TRAP_STATUS, "", &source);
    }
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn a_trap_exits_70_when_nobody_reads_standard_error() {
    for (body, _) in trapping() {
        let source = format!("fn main() -> i64 {{\n{body}\n}}");
        run_with(&built(&source), Stderr::BrokenPipe).assert_exits(TRAP_STATUS, "", &source);
    }
}

/// A program that writes `bad\n` to descriptor 2 without blocking any
/// signal and then exits 70: a trap's write and exit without its mask.
pub(super) fn unmasked() -> Vec<u8> {
    let mut e = Encoder::new();
    let message = e.label();
    e.lea_rip(Reg::Rsi, message).unwrap();
    e.mov_imm64(Reg::Rdx, 4);
    e.mov_imm64(Reg::Rdi, 2);
    e.mov_imm64(Reg::Rax, 1);
    e.syscall();
    e.mov_imm64(Reg::Rdi, 70);
    e.mov_imm64(Reg::Rax, 231);
    e.syscall();
    e.bind(message).unwrap();
    e.data(b"bad\n");
    write_executable(&e.finish().unwrap(), 0).unwrap()
}

/// The program of [`unmasked`]. Under the same conditions as the tests
/// above it is killed by SIGPIPE: so the pipe of those tests really has no
/// reader when the trap writes, and SIGPIPE really has its default action
/// there, and only the trap's own mask lets it exit 70.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn without_the_mask_the_same_write_is_killed_by_sigpipe() {
    let image = unmasked();
    let broken = run_with(&image, Stderr::BrokenPipe);
    assert_eq!(
        (broken.status, broken.signal),
        (None, Some(13)),
        "{broken:?}"
    );
    run_with(&image, Stderr::Closed).assert_exits(70, "", "closed");
    run(&image).assert_exits(70, "bad\n", "captured");
}

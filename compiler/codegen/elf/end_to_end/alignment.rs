//! RSP is a multiple of 16 immediately before every CALL
//! (`docs/architecture/compiler.md`, "Bootstrap implementation contract").
//!
//! Nothing a v0.1 program does depends on the alignment, so a program that
//! runs proves nothing about it. These tests build with
//! [`generate_checking_alignment`], which puts `test rsp, 15` and a jump to
//! a reporting routine before every CALL and changes nothing else: a
//! misaligned call then exits 70 with its own message.

use super::{lowered, run};
use crate::codegen::elf::write_executable;
use crate::codegen::x86_64::{generate, generate_checking_alignment};
use crate::ir::{Block, Function, FunctionId, Instruction, Operation, Program, Terminator, Type};
use crate::ir::{ValueId, verify};

/// What the reporting routine writes.
const MISALIGNED: &str = "vertex: test: stack misaligned at a call\n";

/// `fn a<count>(p1: i64, ...) -> i64`, which returns the sum of its
/// arguments, or 1 when it has none.
fn adder(count: usize) -> String {
    if count == 0 {
        return "fn a0() -> i64 { return 1 }\n".to_owned();
    }
    let parameters: Vec<String> = (1..=count).map(|n| format!("p{n}: i64")).collect();
    let sum: Vec<String> = (1..=count).map(|n| format!("p{n}")).collect();
    format!(
        "fn a{count}({}) -> i64 {{ return {} }}\n",
        parameters.join(", "),
        sum.join(" + ")
    )
}

/// Functions that call every adder, with 0 to 9 arguments; the four
/// differ by a call statement each, so their frames hold an odd and an
/// even number of cells. `main` calls them and a recursion with eight
/// parameters.
fn every_shape_of_call() -> String {
    let mut source: String = (0..=9).map(adder).collect();
    let calls: Vec<String> = (0..=9)
        .map(|count| format!("a{count}({})", vec!["1"; count].join(", ")))
        .collect();
    for extra in 0..4 {
        let statements = "a0()\n".repeat(extra);
        source.push_str(&format!(
            "fn c{extra}() -> i64 {{\n{statements}return {}\n}}\n",
            calls.join(" + ")
        ));
    }
    source.push_str(
        "fn r(n: i64, a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64) -> i64 {
            if n == 0 { return a + g }
            return r(n - 1, a, b, c, d, e, f, g + 1)
        }
        fn main() -> i64 { return c0() + c1() + c2() + c3() + r(10, 1, 0, 0, 0, 0, 0, 0) }",
    );
    source
}

fn cells(function: &Function) -> usize {
    function.slots.len() + function.value_count()
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn every_call_is_made_with_rsp_a_multiple_of_16() {
    let source = every_shape_of_call();
    let program = lowered(&source);
    // The callers really have frames of both parities before rounding.
    let parities: Vec<usize> = program
        .functions
        .iter()
        .filter(|function| function.name.starts_with('c'))
        .map(|function| cells(function) % 2)
        .collect();
    assert!(
        parities.contains(&0) && parities.contains(&1),
        "{parities:?}"
    );
    let code = generate_checking_alignment(verify(&program).unwrap()).unwrap();
    let image = write_executable(&code.bytes, code.entry).unwrap();
    // Each c<n> returns 1 + 1 + 2 + ... + 9 = 46; r gives 1 + 10.
    run(&image).assert_exits(4 * 46 + 11, "", &source);
}

/// The check fires when the stack is misaligned: here the start code's
/// `and rsp, -16` is replaced by `push rax` and three NOPs, which leaves
/// RSP 8 below the multiple of 16 that Linux starts a process with.
#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn the_check_reports_a_misaligned_call() {
    let program = lowered("fn main() -> i64 { return 3 }");
    let mut code = generate_checking_alignment(verify(&program).unwrap()).unwrap();
    assert_eq!(&code.bytes[..4], [0x48, 0x83, 0xe4, 0xf0]);
    code.bytes[..4].copy_from_slice(&[0x50, 0x90, 0x90, 0x90]);
    let image = write_executable(&code.bytes, code.entry).unwrap();
    run(&image).assert_exits(70, MISALIGNED, "a misaligned start");
}

/// A function of `parameters` parameters with `cells` cells in all: one
/// value, and the rest slots.
fn function_with_cells(parameters: usize, cells: usize) -> Function {
    Function {
        name: format!("f{parameters}_{cells}"),
        parameter_count: parameters,
        return_type: Type::I64,
        slots: vec![Type::I64; cells - 1],
        blocks: vec![Block {
            instructions: vec![Instruction::Define {
                result: ValueId(0),
                operation: Operation::Integer(0),
            }],
            terminator: Terminator::Return(ValueId(0)),
        }],
    }
}

/// The frame each function reserves, read from the emitted bytes: every
/// function starts `push rbp; mov rbp, rsp; sub rsp, imm32`.
#[test]
fn the_emitted_frames_are_multiples_of_16() {
    let shapes = [
        (0, 1),
        (0, 2),
        (0, 3),
        (1, 4),
        (2, 5),
        (0, 6),
        (7, 8),
        (8, 9),
    ];
    let mut functions: Vec<Function> = shapes
        .iter()
        .map(|&(parameters, cells)| function_with_cells(parameters, cells))
        .collect();
    functions.push(function_with_cells(0, 1));
    functions.last_mut().unwrap().name = "main".to_owned();
    let program = Program {
        functions,
        entry: FunctionId(shapes.len()),
    };
    let code = generate(verify(&program).unwrap()).unwrap();
    let frames: Vec<u32> = code
        .functions
        .iter()
        .map(|&start| {
            assert_eq!(
                &code.bytes[start..start + 7],
                [0x55, 0x48, 0x89, 0xe5, 0x48, 0x81, 0xec]
            );
            u32::from_le_bytes(code.bytes[start + 7..start + 11].try_into().unwrap())
        })
        .collect();
    // 8 bytes a cell, rounded up to 16.
    assert_eq!(frames, [16, 16, 32, 32, 48, 48, 64, 80, 16]);
}

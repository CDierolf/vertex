//! Random programs run by the interpreter of the IR and as executables.
//!
//! Every program whose interpreted run finishes must end the same way as
//! a process: a returned value as its low byte with nothing on standard
//! error, a trap as status 70 with its message. A run the interpreter
//! stops (out of steps, or deeper than it follows calls) is counted and
//! not compared. Every fourth program is also built with the alignment
//! check of `alignment.rs` and must end the same way that way too.
//! Every program's code is also held to the bound of ADR-0009 on code and
//! cells for each byte of source (`codegen/x86_64/bound.rs`).

use super::random::Generator;
use super::{AT_ONCE, Run, expected_of, interpreted, lowered, run};
use crate::codegen::elf::write_executable;
use crate::codegen::x86_64::bound::within_bound;
use crate::codegen::x86_64::{Code, generate, generate_checking_alignment};
use crate::ir::lower::interpreter::Outcome;
use crate::ir::{Instruction, Operation, Program, verify};

const PROGRAMS: usize = 8_000;

/// What a share of the programs did.
#[derive(Debug, Default, Clone, Copy)]
struct Tally {
    returned: usize,
    by_zero: usize,
    overflow: usize,
    unfinished: usize,
    compared: usize,
    checked_alignment: usize,
    /// Calls that pass at least one argument on the stack.
    stack_calls: usize,
    /// Calls with an odd number of stack arguments, which need padding.
    padded_calls: usize,
    functions: usize,
    instructions: usize,
}

impl Tally {
    fn add(&mut self, other: &Tally) {
        self.returned += other.returned;
        self.by_zero += other.by_zero;
        self.overflow += other.overflow;
        self.unfinished += other.unfinished;
        self.compared += other.compared;
        self.checked_alignment += other.checked_alignment;
        self.stack_calls += other.stack_calls;
        self.padded_calls += other.padded_calls;
        self.functions += other.functions;
        self.instructions += other.instructions;
    }

    fn count_shape(&mut self, program: &Program) {
        self.functions += program.functions.len();
        for function in &program.functions {
            for block in &function.blocks {
                self.instructions += block.instructions.len() + 1;
                for instruction in &block.instructions {
                    if let Instruction::Define {
                        operation: Operation::Call { arguments, .. },
                        ..
                    } = instruction
                    {
                        let on_stack = arguments.len().saturating_sub(6);
                        self.stack_calls += usize::from(on_stack > 0);
                        self.padded_calls += on_stack % 2;
                    }
                }
            }
        }
    }
}

/// Requires every function's frame, as emitted, to be a multiple of 16.
fn check_frames(code: &Code) -> Result<(), String> {
    for &start in &code.functions {
        let frame = u32::from_le_bytes(code.bytes[start + 7..start + 11].try_into().unwrap());
        if !frame.is_multiple_of(16) {
            return Err(format!("a frame of {frame} bytes at {start}"));
        }
    }
    Ok(())
}

fn compare(run: &Run, expected: (i32, &str), how: &str) -> Result<(), String> {
    let found = (run.status, run.signal, String::from_utf8_lossy(&run.stderr));
    if run.timed_out
        || found != (Some(expected.0), None, expected.1.into())
        || !run.stdout.is_empty()
    {
        return Err(format!("{how}: expected {expected:?}, found {run:?}"));
    }
    Ok(())
}

/// Builds and runs one program and compares it with the interpreter.
fn one(index: usize, source: &str, tally: &mut Tally) -> Result<(), String> {
    let program = lowered(source);
    tally.count_shape(&program);
    let verified = verify(&program).map_err(|errors| format!("{errors:?}"))?;
    let outcome = interpreted(&program);
    match outcome {
        Outcome::Returned(_) => tally.returned += 1,
        Outcome::DivisionByZero => tally.by_zero += 1,
        Outcome::DivisionOverflow => tally.overflow += 1,
        Outcome::OutOfSteps | Outcome::TooDeep => tally.unfinished += 1,
    }
    let code = generate(verified).map_err(|error| error.to_string())?;
    check_frames(&code)?;
    // ADR-0009: the bound on code and cells for each byte of source.
    within_bound(source.len(), &program, &code)?;
    let image = write_executable(&code.bytes, code.entry).map_err(|error| format!("{error:?}"))?;
    let machine = run(&image);
    let Some(expected) = expected_of(outcome) else {
        return Ok(());
    };
    compare(&machine, expected, "as generated")?;
    tally.compared += 1;
    if index.is_multiple_of(4) {
        let checked = generate_checking_alignment(verified).map_err(|error| error.to_string())?;
        let image = write_executable(&checked.bytes, checked.entry)
            .map_err(|error| format!("{error:?}"))?;
        compare(&run(&image), expected, "with the alignment check")?;
        tally.checked_alignment += 1;
    }
    Ok(())
}

#[test]
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    ignore = "requires Linux x86-64 to execute the emitted ELF"
)]
fn random_programs_end_the_same_way_as_ir_and_as_executables() {
    let mut generator = Generator::new(0x0009_C0DE_5EED_0042);
    let sources: Vec<String> = (0..PROGRAMS).map(|_| generator.program()).collect();
    let mut total = Tally::default();
    let results: Vec<Result<Tally, String>> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..AT_ONCE)
            .map(|worker| {
                let sources = &sources;
                scope.spawn(move || {
                    let mut tally = Tally::default();
                    for index in (worker..sources.len()).step_by(AT_ONCE) {
                        let source = &sources[index];
                        one(index, source, &mut tally)
                            .map_err(|problem| format!("program {index}: {problem}\n{source}"))?;
                    }
                    Ok(tally)
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().expect("a worker"))
            .collect()
    });
    for result in results {
        match result {
            Ok(tally) => total.add(&tally),
            Err(problem) => panic!("the machine and the interpreter disagree: {problem}"),
        }
    }
    println!("differential: {total:?}");
    // This seed gives 5,227 returned, 2,727 divided by zero, 46 overflowed,
    // none unfinished, so 8,000 compared and 2,000 with the alignment
    // check; 44,343 calls with stack arguments, 30,000 of them padded. The
    // floors are well below, so that a change to the generator that empties
    // the test is noticed.
    assert_eq!(
        total.returned + total.by_zero + total.overflow + total.unfinished,
        PROGRAMS
    );
    assert!(total.compared >= 7_000, "{total:?}");
    assert!(total.returned >= 4_000, "{total:?}");
    assert!(total.by_zero >= 2_000, "{total:?}");
    assert!(total.overflow >= 25, "{total:?}");
    assert!(total.checked_alignment >= 1_750, "{total:?}");
    assert!(total.stack_calls >= 30_000, "{total:?}");
    assert!(total.padded_calls >= 20_000, "{total:?}");
}

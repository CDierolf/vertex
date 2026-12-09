//! The compiler library's stages in order, for `check` and for `build`.
//!
//! Both commands run the four phases of specification section 6.2 through
//! one function, [`front_end`], so that for the same source they report the
//! same diagnostics and are rejected exactly together (O7). `build` then
//! lowers, verifies and generates; nothing it can meet there is the
//! program's fault (ADR-0009, Z4), so every failure after checking is an
//! internal error.

use vertex_compiler::codegen::elf::executable;
use vertex_compiler::diagnostics::Diagnostic;
use vertex_compiler::ir::lower::{Lowered, lower};
use vertex_compiler::ir::{Place, verify};
use vertex_compiler::semantic::{self, CheckedProgram};
use vertex_compiler::{lexer, parser};

/// Why `build` made no executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The source is not a v0.1 program: status 1.
    Rejected(Vec<Diagnostic>),
    /// A stage after checking failed, which is a defect of the compiler:
    /// status 3. The text is one line for the reader.
    Internal(String),
}

/// The two things the command asks of the compiler. The command uses
/// [`Pipeline::VERTEX`]; a test can put a stand-in in either place to see
/// what the command does when the compiler fails in a way no source can
/// make it fail.
#[derive(Debug, Clone, Copy)]
pub struct Pipeline {
    /// The four phases: nothing, or the diagnostics of the first phase that
    /// rejects the source.
    pub check: fn(&[u8]) -> Result<(), Vec<Diagnostic>>,
    /// The four phases and everything after them: the bytes of the
    /// executable, or why there are none.
    pub build: fn(&[u8]) -> Result<Vec<u8>, Failure>,
}

impl Pipeline {
    /// The compiler.
    pub const VERTEX: Pipeline = Pipeline { check, build };
}

/// Lexing, parsing and checking, and then `then` on the checked program.
/// The tokens, the tree and the checker's tables are dropped before this
/// returns.
fn front_end<T>(
    source: &[u8],
    then: impl FnOnce(&CheckedProgram<'_>) -> T,
) -> Result<T, Vec<Diagnostic>> {
    let tree = {
        let tokens = lexer::lex(source)?;
        parser::parse(&tokens)?
    };
    let checked = semantic::check(&tree)?;
    Ok(then(&checked))
}

/// `vertex check`: the four phases.
///
/// # Errors
///
/// The diagnostics of the first phase that rejects the source.
pub fn check(source: &[u8]) -> Result<(), Vec<Diagnostic>> {
    front_end(source, |_| ())
}

/// `vertex build`: the four phases, lowering, verification and code
/// generation.
///
/// # Errors
///
/// [`Failure::Rejected`] with the same diagnostics as [`check`] gives, or
/// [`Failure::Internal`] when the IR does not verify or code generation
/// refuses the program.
pub fn build(source: &[u8]) -> Result<Vec<u8>, Failure> {
    let lowered = front_end(source, lower).map_err(Failure::Rejected)?;
    generate(&lowered)
}

/// Verification and code generation of lowered IR: what `build` does after
/// checking, every failure of which is internal.
fn generate(lowered: &Lowered) -> Result<Vec<u8>, Failure> {
    let verified = verify(&lowered.program)
        .map_err(|errors| Failure::Internal(unverified(lowered, &errors)))?;
    executable(verified)
        .map_err(|error| Failure::Internal(format!("code generation failed: {error}")))
}

/// The text of an IR verification failure: the first broken rule, and the
/// source position of what broke it when the source map has one.
fn unverified(lowered: &Lowered, errors: &[vertex_compiler::ir::VerifyError]) -> String {
    let Some(first) = errors.first() else {
        return "the IR was rejected without a reason".to_owned();
    };
    let at = match lowered.sources.range(first.place) {
        Some(range) => format!(" (source {})", range.start),
        None if matches!(first.place, Place::Program) => String::new(),
        None => " (no source position)".to_owned(),
    };
    format!(
        "the IR of the program does not verify{at}: {first}; {} problem(s) in all",
        errors.len()
    )
}

#[cfg(test)]
mod tests {
    use super::{Failure, Lowered, Place, build, check, front_end, generate, lower, unverified};
    use vertex_compiler::diagnostics::Kind;
    use vertex_compiler::ir::{
        FunctionId, Instruction, Operation, Problem, SlotId, Type, VerifyError,
    };

    const FACTORIAL: &[u8] = b"fn f(n: i64) -> i64 {\n    if n <= 1 {\n        return 1\n    }\n    return n * f(n - 1)\n}\nfn main() -> i64 {\n    return f(5)\n}\n";

    #[test]
    fn check_and_build_reject_with_the_same_diagnostics() {
        let sources: [&[u8]; 4] = [
            b"@",
            b"fn main() -> i64 { return",
            b"fn main() -> i64 { return x }",
            b"",
        ];
        for source in sources {
            let checked = check(source).expect_err("rejected");

            assert_eq!(build(source), Err(Failure::Rejected(checked)));
        }
    }

    #[test]
    fn a_valid_program_is_built() {
        assert_eq!(check(FACTORIAL), Ok(()));
        let image = build(FACTORIAL).expect("an executable");
        assert_eq!(&image[..4], b"\x7fELF");
    }

    #[test]
    fn a_verification_failure_names_the_source_position_of_its_first_problem() {
        // Lowered IR always verifies, so break it by hand without moving
        // any instruction: `return y` loads a new slot that nothing stores.
        let source = b"fn main() -> i64 {\n    let y = 1\n    return y\n}\n";
        let mut lowered = front_end(source, lower).expect("checked");
        let function = &mut lowered.program.functions[0];
        let empty = SlotId(function.slots.len());
        function.slots.push(Type::I64);
        for instruction in &mut function.blocks[0].instructions {
            if let Instruction::Define {
                operation: Operation::Load(slot),
                ..
            } = instruction
            {
                *slot = empty;
            }
        }

        let failure = generate(&lowered);

        let Err(Failure::Internal(text)) = failure else {
            panic!("not an internal error: {failure:?}");
        };
        assert!(
            text.starts_with("the IR of the program does not verify"),
            "{text}"
        );
        assert!(text.contains("(source 3:12)"), "{text}");
        assert!(!text.contains('\n'), "{text}");
    }

    /// Two functions, whose source ranges start at different places.
    fn two_functions() -> Lowered {
        let source = b"fn f() -> i64 {\n    return 1\n}\nfn main() -> i64 {\n    return f()\n}\n";
        front_end(source, lower).expect("checked")
    }

    fn broken(place: Place) -> VerifyError {
        VerifyError {
            place,
            problem: Problem::DuplicateName,
        }
    }

    #[test]
    fn a_verification_failure_names_the_first_problem_and_counts_them_all() {
        let lowered = two_functions();
        let at = |function| {
            let place = Place::Function(FunctionId(function));
            lowered.sources.range(place).expect("a range").start
        };
        assert_ne!(at(0), at(1));
        let errors = [
            broken(Place::Function(FunctionId(1))),
            broken(Place::Function(FunctionId(0))),
        ];

        let text = unverified(&lowered, &errors);

        let expected = format!(
            "the IR of the program does not verify (source {}): {}; 2 problem(s) in all",
            at(1),
            errors[0]
        );
        assert_eq!(text, expected);
    }

    #[test]
    fn a_problem_without_a_source_position_says_so_unless_it_is_the_program() {
        let lowered = two_functions();
        let program = [broken(Place::Program)];
        let nowhere = [broken(Place::Function(FunctionId(7)))];

        let of_the_program = unverified(&lowered, &program);
        let without = unverified(&lowered, &nowhere);

        assert_eq!(
            of_the_program,
            format!(
                "the IR of the program does not verify: {}; 1 problem(s) in all",
                program[0]
            )
        );
        assert_eq!(
            without,
            format!(
                "the IR of the program does not verify (no source position): {}; 1 problem(s) in all",
                nowhere[0]
            )
        );
    }

    #[test]
    fn a_program_code_generation_refuses_is_an_internal_error() {
        // No source within the limit can do this (ADR-0009); a frame of
        // 268,435,454 cells, about 270 MB of IR, is refused (VTX-009).
        let source = b"fn main() -> i64 {\n    return 0\n}\n";
        let mut lowered = front_end(source, lower).expect("checked");
        lowered.program.functions[0]
            .slots
            .resize(268_435_454, Type::I64);

        let failure = generate(&lowered);

        let Err(Failure::Internal(text)) = failure else {
            panic!("not an internal error: {failure:?}");
        };
        assert!(
            text.starts_with("code generation failed: function f0 needs a stack frame"),
            "{text}"
        );
    }

    #[test]
    fn the_size_limit_is_the_first_phase_of_both() {
        let mut source = b"fn main() -> i64 { return 0 }\n//".to_vec();
        source.resize(vertex_compiler::lexer::MAX_SOURCE_BYTES + 1, b'x');

        let checked = check(&source).expect_err("too large");

        assert_eq!(checked.len(), 1);
        assert_eq!(checked[0].kind, Kind::SourceTooLarge);
        assert_eq!(build(&source), Err(Failure::Rejected(checked)));
    }
}

//! The largest frame the encoding allows, on whole programs: a function
//! with 268,435,453 slots and one value has the largest frame,
//! 2,147,483,632 bytes, and one more slot is refused. The slots cost one
//! byte each in the IR, so each program here takes about 270 MB; no code is
//! emitted for a slot nothing uses, and nothing here is run.

use super::{CodegenError, generate};
use crate::codegen::elf::{ExecutableError, executable};
use crate::ir::{
    Block, Function, FunctionId, Instruction, Operation, Program, Terminator, Type, ValueId, verify,
};

fn with_slots(slots: usize) -> Program {
    let small = Function {
        name: "small".to_owned(),
        parameter_count: 0,
        return_type: Type::I64,
        slots: Vec::new(),
        blocks: vec![Block {
            instructions: vec![Instruction::Define {
                result: ValueId(0),
                operation: Operation::Integer(1),
            }],
            terminator: Terminator::Return(ValueId(0)),
        }],
    };
    let mut large = small.clone();
    large.name = "large".to_owned();
    large.slots = vec![Type::I64; slots];
    Program {
        functions: vec![small, large],
        entry: FunctionId(0),
    }
}

#[test]
fn the_largest_frame_is_generated_and_one_slot_more_is_refused() {
    let program = with_slots(268_435_453);
    let code = generate(verify(&program).unwrap()).unwrap();
    let start = code.functions[1];
    assert_eq!(
        &code.bytes[start..start + 11],
        [
            0x55, 0x48, 0x89, 0xe5, 0x48, 0x81, 0xec, 0xf0, 0xff, 0xff, 0x7f
        ]
    );
    // The one value is the last cell: rbp - 2,147,483,632.
    let store = start + 11 + 10;
    assert_eq!(
        &code.bytes[store..store + 7],
        [0x48, 0x89, 0x85, 0x10, 0x00, 0x00, 0x80]
    );
    drop(code);
    drop(program);

    let program = with_slots(268_435_454);
    let refused = CodegenError::FrameTooLarge {
        function: FunctionId(1),
    };
    assert_eq!(generate(verify(&program).unwrap()).err(), Some(refused));
    assert_eq!(
        executable(verify(&program).unwrap()).err(),
        Some(ExecutableError::Code(refused))
    );
}

#[test]
fn the_errors_say_what_does_not_fit() {
    let frame = CodegenError::FrameTooLarge {
        function: FunctionId(3),
    };
    assert_eq!(
        frame.to_string(),
        "function f3 needs a stack frame larger than 2147483632 bytes"
    );
    assert_eq!(
        CodegenError::CodeTooLarge.to_string(),
        "the code is too large for 32-bit relative jumps"
    );
    assert_eq!(ExecutableError::Code(frame).to_string(), frame.to_string());
}

//! Whole listings of generated code, derived by hand from the layout that
//! the module documentation describes and the encodings of
//! `instructions.rs`, and written before the generator existed. Each
//! comment gives the offset of the instruction and, for a relative field,
//! the arithmetic of its value: target minus the end of the field.

use super::{Code, generate};
use crate::ir::{
    BinaryOperator, Block, BlockId, Function, FunctionId, Instruction, Operation, Program, SlotId,
    Terminator, Type, UnaryOperator, ValueId, verify,
};

/// `and rsp, -16; call <main>; mov rdi, rax; mov rax, 231; syscall`, for
/// an entry function that starts at `main`.
fn start(main: i32) -> Vec<u8> {
    let mut bytes = vec![0x48, 0x83, 0xe4, 0xf0, 0xe8];
    bytes.extend((main - 9).to_le_bytes());
    bytes.extend([0x48, 0x89, 0xc7]);
    bytes.extend([0x48, 0xb8, 0xe7, 0, 0, 0, 0, 0, 0, 0]);
    bytes.extend([0x0f, 0x05]);
    bytes
}

/// The trap routines and their data. Nothing in them depends on where
/// they start. R is their first byte.
fn runtime() -> Vec<u8> {
    let mut bytes = vec![
        // R+0, division by zero: lea r8, [rip + 143 - 7]; mov r9, 31; jmp R+44 (44 - 22).
        0x4c, 0x8d, 0x05, 0x88, 0x00, 0x00, 0x00, //
        0x49, 0xb9, 0x1f, 0, 0, 0, 0, 0, 0, 0, //
        0xe9, 0x16, 0x00, 0x00, 0x00, //
        // R+22, overflow: lea r8, [rip + 174 - 29]; mov r9, 43; jmp R+44 (44 - 44).
        0x4c, 0x8d, 0x05, 0x91, 0x00, 0x00, 0x00, //
        0x49, 0xb9, 0x2b, 0, 0, 0, 0, 0, 0, 0, //
        0xe9, 0x00, 0x00, 0x00, 0x00, //
        // R+44: rt_sigprocmask(SIG_BLOCK, &set, NULL, 8); set at R+217 (217 - 71).
        0x48, 0xb8, 0x0e, 0, 0, 0, 0, 0, 0, 0, //
        0x48, 0xbf, 0, 0, 0, 0, 0, 0, 0, 0, //
        0x48, 0x8d, 0x35, 0x92, 0x00, 0x00, 0x00, //
        0x48, 0xba, 0, 0, 0, 0, 0, 0, 0, 0, //
        0x49, 0xba, 0x08, 0, 0, 0, 0, 0, 0, 0, //
        0x0f, 0x05, //
        // R+93: write(2, r8, r9).
        0x48, 0xb8, 0x01, 0, 0, 0, 0, 0, 0, 0, //
        0x48, 0xbf, 0x02, 0, 0, 0, 0, 0, 0, 0, //
        0x4c, 0x89, 0xc6, //
        0x4c, 0x89, 0xca, //
        0x0f, 0x05, //
        // R+121: exit_group(70).
        0x48, 0xb8, 0xe7, 0, 0, 0, 0, 0, 0, 0, //
        0x48, 0xbf, 0x46, 0, 0, 0, 0, 0, 0, 0, //
        0x0f, 0x05,
    ];
    // R+143 and R+174.
    bytes.extend(b"vertex: trap: division by zero\n");
    bytes.extend(b"vertex: trap: integer overflow in division\n");
    // R+217: the signal set with SIGPIPE (13), bit 12, in byte 1, and
    // SIGXFSZ (25), bit 24, in byte 3 (section 5.2, step 1; ADR-0014 Y1).
    bytes.extend([0x00, 0x10, 0, 0x01, 0, 0, 0, 0]);
    bytes
}

fn generated(program: &Program) -> Code {
    let verified = verify(program).expect("the verifier accepts the program");
    generate(verified).expect("the program fits the encoding")
}

fn define(result: usize, operation: Operation) -> Instruction {
    Instruction::Define {
        result: ValueId(result),
        operation,
    }
}

fn binary(result: usize, operator: BinaryOperator, left: usize, right: usize) -> Instruction {
    define(
        result,
        Operation::Binary {
            operator,
            left: ValueId(left),
            right: ValueId(right),
        },
    )
}

fn main_with(slots: Vec<Type>, blocks: Vec<Block>) -> Function {
    Function {
        name: "main".to_owned(),
        parameter_count: 0,
        return_type: Type::I64,
        slots,
        blocks,
    }
}

fn program(functions: Vec<Function>, entry: usize) -> Program {
    Program {
        functions,
        entry: FunctionId(entry),
    }
}

#[test]
fn the_whole_program_that_returns_seven() {
    let main = main_with(
        Vec::new(),
        vec![Block {
            instructions: vec![define(0, Operation::Integer(7))],
            terminator: Terminator::Return(ValueId(0)),
        }],
    );
    let code = generated(&program(vec![main], 0));
    let mut expected = start(24);
    expected.extend([
        0x55, // 24: push rbp
        0x48, 0x89, 0xe5, // mov rbp, rsp
        0x48, 0x81, 0xec, 0x10, 0, 0, 0, // sub rsp, 16: one cell, rounded up
        0x48, 0xb8, 7, 0, 0, 0, 0, 0, 0, 0, // mov rax, 7
        0x48, 0x89, 0x85, 0xf8, 0xff, 0xff, 0xff, // mov [rbp - 8], rax
        0x48, 0x8b, 0x85, 0xf8, 0xff, 0xff, 0xff, // mov rax, [rbp - 8]
        0x48, 0x89, 0xec, // mov rsp, rbp
        0x5d, // pop rbp
        0xc3, // ret
    ]);
    expected.extend(runtime());
    assert_eq!(code.bytes, expected);
    assert_eq!(code.bytes.len(), 289);
    assert_eq!(code.entry, 0);
    assert_eq!(code.functions, [24]);
}

/// The guards of ADR-0005: zero traps, `-1` with the least dividend traps
/// for `/`, and `-1` gives 0 for `%` without dividing.
#[test]
fn division_and_remainder_with_their_guards() {
    let main = main_with(
        Vec::new(),
        vec![Block {
            instructions: vec![
                define(0, Operation::Integer(7)),
                define(1, Operation::Integer(2)),
                binary(2, BinaryOperator::Divide, 0, 1),
                binary(3, BinaryOperator::Remainder, 0, 1),
            ],
            terminator: Terminator::Return(ValueId(3)),
        }],
    );
    let code = generated(&program(vec![main], 0));
    let expected: &[u8] = &[
        0x55, 0x48, 0x89, 0xe5, // 24
        0x48, 0x81, 0xec, 0x20, 0, 0, 0, // sub rsp, 32: four cells
        0x48, 0xb8, 7, 0, 0, 0, 0, 0, 0, 0, // 35
        0x48, 0x89, 0x85, 0xf8, 0xff, 0xff, 0xff, // v0 at rbp - 8
        0x48, 0xb8, 2, 0, 0, 0, 0, 0, 0, 0, // 52
        0x48, 0x89, 0x85, 0xf0, 0xff, 0xff, 0xff, // v1 at rbp - 16
        // 69: v2 = v0 / v1
        0x48, 0x8b, 0x85, 0xf8, 0xff, 0xff, 0xff, // mov rax, [rbp - 8]
        0x48, 0x8b, 0x8d, 0xf0, 0xff, 0xff, 0xff, // mov rcx, [rbp - 16]
        0x48, 0x85, 0xc9, // 83: test rcx, rcx
        0x0f, 0x84, 0x83, 0, 0, 0, // 86: je 223 (223 - 92)
        0x48, 0xba, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, // 92: mov rdx, -1
        0x48, 0x39, 0xd1, // 102: cmp rcx, rdx
        0x0f, 0x85, 0x13, 0, 0, 0, // 105: jne 130 (130 - 111)
        0x48, 0xba, 0, 0, 0, 0, 0, 0, 0, 0x80, // 111: mov rdx, i64::MIN
        0x48, 0x39, 0xd0, // 121: cmp rax, rdx
        0x0f, 0x84, 0x73, 0, 0, 0, // 124: je 245 (245 - 130)
        0x48, 0x99, // 130: cqo
        0x48, 0xf7, 0xf9, // 132: idiv rcx
        0x48, 0x89, 0x85, 0xe8, 0xff, 0xff, 0xff, // 135: mov [rbp - 24], rax
        // 142: v3 = v0 % v1
        0x48, 0x8b, 0x85, 0xf8, 0xff, 0xff, 0xff, //
        0x48, 0x8b, 0x8d, 0xf0, 0xff, 0xff, 0xff, //
        0x48, 0x85, 0xc9, // 156
        0x0f, 0x84, 0x3a, 0, 0, 0, // 159: je 223 (223 - 165)
        0x48, 0xba, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, // 165
        0x48, 0x39, 0xd1, // 175
        0x0f, 0x85, 0x0f, 0, 0, 0, // 178: jne 199 (199 - 184)
        0x48, 0xba, 0, 0, 0, 0, 0, 0, 0, 0, // 184: mov rdx, 0
        0xe9, 0x05, 0, 0, 0, // 194: jmp 204 (204 - 199)
        0x48, 0x99, // 199: cqo
        0x48, 0xf7, 0xf9, // idiv rcx
        0x48, 0x89, 0x95, 0xe0, 0xff, 0xff, 0xff, // 204: mov [rbp - 32], rdx
        // 211: return v3
        0x48, 0x8b, 0x85, 0xe0, 0xff, 0xff, 0xff, //
        0x48, 0x89, 0xec, 0x5d, 0xc3,
    ];
    assert_eq!(&code.bytes[24..223], expected);
    assert_eq!(&code.bytes[223..], runtime());
}

/// A comparison, `!`, a store, a jump, a branch and a negation.
#[test]
fn comparison_not_branch_and_negation() {
    let instructions = |list: Vec<Instruction>, terminator| Block {
        instructions: list,
        terminator,
    };
    let main = main_with(
        vec![Type::Bool],
        vec![
            instructions(
                vec![
                    define(0, Operation::Integer(1)),
                    define(1, Operation::Integer(2)),
                    binary(2, BinaryOperator::Less, 0, 1),
                    define(
                        3,
                        Operation::Unary {
                            operator: UnaryOperator::Not,
                            operand: ValueId(2),
                        },
                    ),
                    Instruction::Store {
                        slot: SlotId(0),
                        value: ValueId(3),
                    },
                ],
                Terminator::Jump(BlockId(1)),
            ),
            instructions(
                vec![define(4, Operation::Load(SlotId(0)))],
                Terminator::Branch {
                    condition: ValueId(4),
                    if_true: BlockId(2),
                    if_false: BlockId(3),
                },
            ),
            instructions(
                vec![
                    define(5, Operation::Integer(3)),
                    define(
                        6,
                        Operation::Unary {
                            operator: UnaryOperator::Negate,
                            operand: ValueId(5),
                        },
                    ),
                ],
                Terminator::Return(ValueId(6)),
            ),
            instructions(
                vec![define(7, Operation::Integer(4))],
                Terminator::Return(ValueId(7)),
            ),
        ],
    );
    let code = generated(&program(vec![main], 0));
    let expected: &[u8] = &[
        0x55, 0x48, 0x89, 0xe5, // 24
        0x48, 0x81, 0xec, 0x50, 0, 0, 0, // sub rsp, 80: nine cells, rounded up
        // 35: block 0. The slot is at rbp - 8, v0 to v7 from rbp - 16 down.
        0x48, 0xb8, 1, 0, 0, 0, 0, 0, 0, 0, //
        0x48, 0x89, 0x85, 0xf0, 0xff, 0xff, 0xff, //
        0x48, 0xb8, 2, 0, 0, 0, 0, 0, 0, 0, // 52
        0x48, 0x89, 0x85, 0xe8, 0xff, 0xff, 0xff, //
        0x48, 0x8b, 0x85, 0xf0, 0xff, 0xff, 0xff, // 69: mov rax, [v0]
        0x48, 0x8b, 0x8d, 0xe8, 0xff, 0xff, 0xff, // mov rcx, [v1]
        0x48, 0x39, 0xc8, // 83: cmp rax, rcx
        0x0f, 0x9c, 0xc0, // setl al
        0x48, 0x0f, 0xb6, 0xc0, // movzx rax, al
        0x48, 0x89, 0x85, 0xe0, 0xff, 0xff, 0xff, // 93: mov [v2], rax
        0x48, 0x8b, 0x85, 0xe0, 0xff, 0xff, 0xff, // 100: mov rax, [v2]
        0x48, 0x85, 0xc0, // test rax, rax
        0x0f, 0x94, 0xc0, // sete al
        0x48, 0x0f, 0xb6, 0xc0, // movzx rax, al
        0x48, 0x89, 0x85, 0xd8, 0xff, 0xff, 0xff, // 117: mov [v3], rax
        0x48, 0x8b, 0x85, 0xd8, 0xff, 0xff, 0xff, // 124: store: mov rax, [v3]
        0x48, 0x89, 0x85, 0xf8, 0xff, 0xff, 0xff, // mov [slot 0], rax
        0xe9, 0, 0, 0, 0, // 138: jmp 143 (143 - 143)
        // 143: block 1
        0x48, 0x8b, 0x85, 0xf8, 0xff, 0xff, 0xff, // mov rax, [slot 0]
        0x48, 0x89, 0x85, 0xd0, 0xff, 0xff, 0xff, // mov [v4], rax
        0x48, 0x8b, 0x85, 0xd0, 0xff, 0xff, 0xff, // 157: mov rax, [v4]
        0x48, 0x85, 0xc0, // test rax, rax
        0x0f, 0x85, 0x05, 0, 0, 0, // 167: jne 178 (178 - 173)
        0xe9, 0x2e, 0, 0, 0, // 173: jmp 224 (224 - 178)
        // 178: block 2
        0x48, 0xb8, 3, 0, 0, 0, 0, 0, 0, 0, //
        0x48, 0x89, 0x85, 0xc8, 0xff, 0xff, 0xff, //
        0x48, 0x8b, 0x85, 0xc8, 0xff, 0xff, 0xff, // 195
        0x48, 0xf7, 0xd8, // neg rax
        0x48, 0x89, 0x85, 0xc0, 0xff, 0xff, 0xff, // 205: mov [v6], rax
        0x48, 0x8b, 0x85, 0xc0, 0xff, 0xff, 0xff, // 212
        0x48, 0x89, 0xec, 0x5d, 0xc3, //
        // 224: block 3
        0x48, 0xb8, 4, 0, 0, 0, 0, 0, 0, 0, //
        0x48, 0x89, 0x85, 0xb8, 0xff, 0xff, 0xff, //
        0x48, 0x8b, 0x85, 0xb8, 0xff, 0xff, 0xff, // 241
        0x48, 0x89, 0xec, 0x5d, 0xc3,
    ];
    assert_eq!(&code.bytes[24..253], expected);
    assert_eq!(&code.bytes[253..], runtime());
}

/// A call with seven arguments: padding, the seventh pushed, six in
/// registers, the area given back after the call. The entry is the second
/// function, so the start code does not simply call the first.
#[test]
fn a_call_with_a_stack_argument_and_the_arithmetic() {
    let callee = Function {
        name: "seventh".to_owned(),
        parameter_count: 7,
        return_type: Type::I64,
        slots: vec![Type::I64; 7],
        blocks: vec![Block {
            instructions: vec![define(0, Operation::Load(SlotId(6)))],
            terminator: Terminator::Return(ValueId(0)),
        }],
    };
    let mut instructions: Vec<Instruction> = (0..7)
        .map(|value| define(value, Operation::Integer(i64::try_from(value).unwrap() + 1)))
        .collect();
    instructions.push(define(
        7,
        Operation::Call {
            function: FunctionId(0),
            arguments: (0..7).map(ValueId).collect(),
        },
    ));
    instructions.push(binary(8, BinaryOperator::Add, 7, 0));
    instructions.push(binary(9, BinaryOperator::Subtract, 8, 1));
    instructions.push(binary(10, BinaryOperator::Multiply, 9, 2));
    let main = main_with(
        Vec::new(),
        vec![Block {
            instructions,
            terminator: Terminator::Return(ValueId(10)),
        }],
    );
    let code = generated(&program(vec![callee, main], 1));
    let mut expected = start(117);
    expected.extend([
        0x55, 0x48, 0x89, 0xe5, // 24: seventh
        0x48, 0x81, 0xec, 0x40, 0, 0, 0, // sub rsp, 64: eight cells
        0x48, 0x89, 0xbd, 0xf8, 0xff, 0xff, 0xff, // 35: mov [rbp - 8], rdi
        0x48, 0x89, 0xb5, 0xf0, 0xff, 0xff, 0xff, // mov [rbp - 16], rsi
        0x48, 0x89, 0x95, 0xe8, 0xff, 0xff, 0xff, // mov [rbp - 24], rdx
        0x48, 0x89, 0x8d, 0xe0, 0xff, 0xff, 0xff, // mov [rbp - 32], rcx
        0x4c, 0x89, 0x85, 0xd8, 0xff, 0xff, 0xff, // mov [rbp - 40], r8
        0x4c, 0x89, 0x8d, 0xd0, 0xff, 0xff, 0xff, // mov [rbp - 48], r9
        0x48, 0x8b, 0x85, 0x10, 0, 0, 0, // 77: mov rax, [rbp + 16]
        0x48, 0x89, 0x85, 0xc8, 0xff, 0xff, 0xff, // mov [rbp - 56], rax
        0x48, 0x8b, 0x85, 0xc8, 0xff, 0xff, 0xff, // 91: v0 = slot 6
        0x48, 0x89, 0x85, 0xc0, 0xff, 0xff, 0xff, //
        0x48, 0x8b, 0x85, 0xc0, 0xff, 0xff, 0xff, // 105: return v0
        0x48, 0x89, 0xec, 0x5d, 0xc3, //
        0x55, 0x48, 0x89, 0xe5, // 117: main
        0x48, 0x81, 0xec, 0x60, 0, 0, 0, // sub rsp, 96: eleven cells
    ]);
    for value in 0..7u8 {
        // 128 + 17 * value: v<value> = value + 1, at rbp - 8 * (value + 1).
        expected.extend([0x48, 0xb8, value + 1, 0, 0, 0, 0, 0, 0, 0]);
        expected.extend([0x48, 0x89, 0x85, 0xf8 - 8 * value, 0xff, 0xff, 0xff]);
    }
    expected.extend([
        0x48, 0x81, 0xec, 0x08, 0, 0, 0, // 247: sub rsp, 8, the padding
        0x48, 0x8b, 0x85, 0xc8, 0xff, 0xff, 0xff, // mov rax, [v6]
        0x50, // push rax
        0x48, 0x8b, 0xbd, 0xf8, 0xff, 0xff, 0xff, // 262: mov rdi, [v0]
        0x48, 0x8b, 0xb5, 0xf0, 0xff, 0xff, 0xff, // mov rsi, [v1]
        0x48, 0x8b, 0x95, 0xe8, 0xff, 0xff, 0xff, // mov rdx, [v2]
        0x48, 0x8b, 0x8d, 0xe0, 0xff, 0xff, 0xff, // mov rcx, [v3]
        0x4c, 0x8b, 0x85, 0xd8, 0xff, 0xff, 0xff, // mov r8, [v4]
        0x4c, 0x8b, 0x8d, 0xd0, 0xff, 0xff, 0xff, // mov r9, [v5]
        0xe8, 0xe3, 0xfe, 0xff, 0xff, // 304: call 24 (24 - 309 = -285)
        0x48, 0x81, 0xc4, 0x10, 0, 0, 0, // 309: add rsp, 16
        0x48, 0x89, 0x85, 0xc0, 0xff, 0xff, 0xff, // mov [v7], rax
        0x48, 0x8b, 0x85, 0xc0, 0xff, 0xff, 0xff, // 323: v8 = v7 + v0
        0x48, 0x8b, 0x8d, 0xf8, 0xff, 0xff, 0xff, //
        0x48, 0x01, 0xc8, // add rax, rcx
        0x48, 0x89, 0x85, 0xb8, 0xff, 0xff, 0xff, //
        0x48, 0x8b, 0x85, 0xb8, 0xff, 0xff, 0xff, // 347: v9 = v8 - v1
        0x48, 0x8b, 0x8d, 0xf0, 0xff, 0xff, 0xff, //
        0x48, 0x29, 0xc8, // sub rax, rcx
        0x48, 0x89, 0x85, 0xb0, 0xff, 0xff, 0xff, //
        0x48, 0x8b, 0x85, 0xb0, 0xff, 0xff, 0xff, // 371: v10 = v9 * v2
        0x48, 0x8b, 0x8d, 0xe8, 0xff, 0xff, 0xff, //
        0x48, 0x0f, 0xaf, 0xc1, // imul rax, rcx
        0x48, 0x89, 0x85, 0xa8, 0xff, 0xff, 0xff, //
        0x48, 0x8b, 0x85, 0xa8, 0xff, 0xff, 0xff, // 396: return v10
        0x48, 0x89, 0xec, 0x5d, 0xc3,
    ]);
    expected.extend(runtime());
    assert_eq!(code.bytes, expected);
    assert_eq!(code.entry, 0);
    assert_eq!(code.functions, [24, 117]);
}

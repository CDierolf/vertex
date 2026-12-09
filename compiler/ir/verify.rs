//! The IR verifier: every rule that `compiler/ir/mod.rs` states.
//!
//! The rules, and where each is checked:
//!
//! - the program: the entry and the names of the functions, in [`verify`];
//! - a function: its slots, blocks and result names, in `Checker::check`;
//! - an instruction or a terminator: that what it names exists, that its
//!   operands are defined earlier in the same block, and their types;
//! - a load: that its slot holds something, in `initialization`.
//!
//! "Earlier in the same block" is the whole rule for values in the v0.1 IR.
//! It is stricter than dominance on purpose: nothing but a slot carries a
//! value from one block to another, so the verifier needs no dominator tree
//! and a backend may forget every value at the end of a block.
//!
//! Types are checked in every block, whether or not it can be reached. A
//! value has no type when its definition cannot give one: a load of a slot
//! that does not exist, or a call of a function that does not exist. Using
//! such a value is not a second error. An operator fixes the type of its
//! result whatever its operands are, so the result of an operation with a
//! wrong operand keeps that type and is checked where it is used.

use super::initialization::loads_of_empty_slots;
use super::{
    BinaryOperator, Block, BlockId, Function, FunctionId, Instruction, Operation, Program, SlotId,
    Terminator, Type, UnaryOperator, ValueId,
};
use std::collections::{HashMap, HashSet};
use std::fmt;

/// A program that [`verify`] accepted.
#[derive(Clone, Copy, Debug)]
pub struct Verified<'a>(&'a Program);

impl<'a> Verified<'a> {
    /// The program.
    #[must_use]
    pub fn program(self) -> &'a Program {
        self.0
    }
}

/// Where in a program a rule is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The program as a whole.
    Program,
    /// A function as a whole.
    Function(FunctionId),
    /// An instruction, by its position in its block.
    Instruction {
        /// The function.
        function: FunctionId,
        /// The block.
        block: BlockId,
        /// The position of the instruction in the block, from 0.
        index: usize,
    },
    /// The terminator of a block.
    Terminator {
        /// The function.
        function: FunctionId,
        /// The block.
        block: BlockId,
    },
}

/// Which rule is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The entry names no function.
    UnknownEntry,
    /// The entry function takes arguments or does not return an integer.
    EntrySignature,
    /// An earlier function has the same name.
    DuplicateName,
    /// The function has fewer slots than parameters.
    MissingParameterSlots,
    /// The function has no block.
    NoBlocks,
    /// The result is named by a number that is not below the number of
    /// defining instructions of the function.
    ResultOutOfRange(ValueId),
    /// An earlier instruction of the function gives its result this name.
    DuplicateResult(ValueId),
    /// The value is not defined earlier in the same block.
    UndefinedValue(ValueId),
    /// The function has no such slot.
    UnknownSlot(SlotId),
    /// The function has no such block.
    UnknownBlock(BlockId),
    /// The program has no such function.
    UnknownFunction(FunctionId),
    /// A value has the type `found` where `expected` is required.
    WrongType {
        /// The type required.
        expected: Type,
        /// The type of the value.
        found: Type,
    },
    /// A call passes `found` arguments to a function of `expected`
    /// parameters.
    WrongArgumentCount {
        /// The number of parameters.
        expected: usize,
        /// The number of arguments.
        found: usize,
    },
    /// The slot is loaded where it may hold nothing: some way from the start
    /// of the function to this load passes no store to it.
    UninitializedSlot(SlotId),
}

/// One broken rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerifyError {
    /// Where.
    pub place: Place,
    /// What.
    pub problem: Problem,
}

impl fmt::Display for Place {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Program => write!(formatter, "program"),
            Self::Function(function) => write!(formatter, "function {function}"),
            Self::Instruction {
                function,
                block,
                index,
            } => write!(
                formatter,
                "function {function}, block {block}, instruction {index}"
            ),
            Self::Terminator { function, block } => {
                write!(formatter, "function {function}, block {block}, terminator")
            }
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownEntry => write!(formatter, "the entry names no function"),
            Self::EntrySignature => write!(
                formatter,
                "the entry function must take no argument and return i64"
            ),
            Self::DuplicateName => write!(formatter, "an earlier function has the same name"),
            Self::MissingParameterSlots => {
                write!(formatter, "the function has fewer slots than parameters")
            }
            Self::NoBlocks => write!(formatter, "the function has no block"),
            Self::ResultOutOfRange(value) => write!(
                formatter,
                "the result name {value} is not below the number of values the function defines"
            ),
            Self::DuplicateResult(value) => write!(
                formatter,
                "the result name {value} is already given earlier in the function"
            ),
            Self::UndefinedValue(value) => {
                write!(formatter, "{value} is not defined earlier in this block")
            }
            Self::UnknownSlot(slot) => write!(formatter, "the function has no slot {slot}"),
            Self::UnknownBlock(block) => write!(formatter, "the function has no block {block}"),
            Self::UnknownFunction(function) => {
                write!(formatter, "the program has no function {function}")
            }
            Self::WrongType { expected, found } => write!(
                formatter,
                "a value of type {found} is used where {expected} is required"
            ),
            Self::WrongArgumentCount { expected, found } => write!(
                formatter,
                "the call passes {found} arguments and the function takes {expected}"
            ),
            Self::UninitializedSlot(slot) => write!(
                formatter,
                "slot {slot} may be loaded before anything is stored in it"
            ),
        }
    }
}

impl fmt::Display for VerifyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.place, self.problem)
    }
}

/// Checks every rule of the IR.
///
/// # Errors
///
/// Every broken rule that was found: first those of the program as a whole,
/// then those of each function in turn, and within a function those of its
/// blocks in order followed by the loads of slots that may hold nothing.
pub fn verify(program: &Program) -> Result<Verified<'_>, Vec<VerifyError>> {
    let mut errors = Vec::new();
    check_entry(program, &mut errors);
    check_names(program, &mut errors);
    for (index, function) in program.functions.iter().enumerate() {
        Checker::new(program, FunctionId(index), function, &mut errors).check();
    }
    if errors.is_empty() {
        Ok(Verified(program))
    } else {
        Err(errors)
    }
}

fn check_entry(program: &Program, errors: &mut Vec<VerifyError>) {
    let problem = match program.functions.get(program.entry.0) {
        None => Problem::UnknownEntry,
        Some(entry) if entry.parameter_count != 0 || entry.return_type != Type::I64 => {
            Problem::EntrySignature
        }
        Some(_) => return,
    };
    errors.push(VerifyError {
        place: Place::Program,
        problem,
    });
}

fn check_names(program: &Program, errors: &mut Vec<VerifyError>) {
    let mut seen = HashSet::new();
    for (index, function) in program.functions.iter().enumerate() {
        if !seen.insert(function.name.as_str()) {
            errors.push(VerifyError {
                place: Place::Function(FunctionId(index)),
                problem: Problem::DuplicateName,
            });
        }
    }
}

/// The check of one function.
struct Checker<'a> {
    program: &'a Program,
    id: FunctionId,
    function: &'a Function,
    errors: &'a mut Vec<VerifyError>,
    /// For each result name the function may use, whether an instruction
    /// seen so far has taken it.
    taken: Vec<bool>,
    /// The values defined so far in the block being checked, each with its
    /// type, or with `None` when its definition is wrong.
    defined: HashMap<ValueId, Option<Type>>,
}

impl<'a> Checker<'a> {
    fn new(
        program: &'a Program,
        id: FunctionId,
        function: &'a Function,
        errors: &'a mut Vec<VerifyError>,
    ) -> Self {
        Self {
            program,
            id,
            function,
            errors,
            taken: vec![false; function.value_count()],
            defined: HashMap::new(),
        }
    }

    fn report(&mut self, place: Place, problem: Problem) {
        self.errors.push(VerifyError { place, problem });
    }

    fn check(mut self) {
        let whole = Place::Function(self.id);
        if self.function.parameter_count > self.function.slots.len() {
            self.report(whole, Problem::MissingParameterSlots);
        }
        if self.function.blocks.is_empty() {
            self.report(whole, Problem::NoBlocks);
        }
        for (index, block) in self.function.blocks.iter().enumerate() {
            self.check_block(BlockId(index), block);
        }
        for (block, index, slot) in loads_of_empty_slots(self.function) {
            let place = Place::Instruction {
                function: self.id,
                block,
                index,
            };
            self.report(place, Problem::UninitializedSlot(slot));
        }
    }

    fn check_block(&mut self, id: BlockId, block: &Block) {
        // A new map, not a cleared one: clearing costs the size the map once
        // had, which one long block would charge to every block after it.
        self.defined = HashMap::new();
        for (index, instruction) in block.instructions.iter().enumerate() {
            let place = Place::Instruction {
                function: self.id,
                block: id,
                index,
            };
            match instruction {
                Instruction::Define { result, operation } => {
                    let result_type = self.operation_type(place, operation);
                    self.take_name(place, *result);
                    self.defined.insert(*result, result_type);
                }
                Instruction::Store { slot, value } => {
                    let slot_type = self.slot_type(place, *slot);
                    self.operand(place, *value, slot_type);
                }
            }
        }
        let place = Place::Terminator {
            function: self.id,
            block: id,
        };
        self.check_terminator(place, &block.terminator);
    }

    fn check_terminator(&mut self, place: Place, terminator: &Terminator) {
        match terminator {
            Terminator::Jump(target) => self.target(place, *target),
            Terminator::Branch {
                condition,
                if_true,
                if_false,
            } => {
                self.operand(place, *condition, Some(Type::Bool));
                self.target(place, *if_true);
                self.target(place, *if_false);
            }
            Terminator::Return(value) => {
                self.operand(place, *value, Some(self.function.return_type));
            }
        }
    }

    fn target(&mut self, place: Place, block: BlockId) {
        if block.0 >= self.function.blocks.len() {
            self.report(place, Problem::UnknownBlock(block));
        }
    }

    /// Records that an instruction names its result `result`.
    fn take_name(&mut self, place: Place, result: ValueId) {
        let problem = match self.taken.get_mut(result.0) {
            None => Problem::ResultOutOfRange(result),
            Some(taken) => {
                if !std::mem::replace(taken, true) {
                    return;
                }
                Problem::DuplicateResult(result)
            }
        };
        self.report(place, problem);
    }

    /// Checks a use of `value` where a value of type `expected` is required,
    /// or of any type when `expected` is `None`, and gives the type of the
    /// value where it is known.
    fn operand(&mut self, place: Place, value: ValueId, expected: Option<Type>) -> Option<Type> {
        let Some(found) = self.defined.get(&value).copied() else {
            self.report(place, Problem::UndefinedValue(value));
            return None;
        };
        if let (Some(expected), Some(found)) = (expected, found)
            && expected != found
        {
            self.report(place, Problem::WrongType { expected, found });
        }
        found
    }

    fn slot_type(&mut self, place: Place, slot: SlotId) -> Option<Type> {
        let found = self.function.slots.get(slot.0).copied();
        if found.is_none() {
            self.report(place, Problem::UnknownSlot(slot));
        }
        found
    }

    /// Checks an operation and gives the type of its result, or `None` when
    /// the operation names something that does not exist.
    fn operation_type(&mut self, place: Place, operation: &Operation) -> Option<Type> {
        match operation {
            Operation::Integer(_) => Some(Type::I64),
            Operation::Boolean(_) => Some(Type::Bool),
            Operation::Load(slot) => self.slot_type(place, *slot),
            Operation::Unary { operator, operand } => {
                let both = match operator {
                    UnaryOperator::Negate => Type::I64,
                    UnaryOperator::Not => Type::Bool,
                };
                self.operand(place, *operand, Some(both));
                Some(both)
            }
            Operation::Binary {
                operator,
                left,
                right,
            } => Some(self.binary_type(place, *operator, *left, *right)),
            Operation::Call {
                function,
                arguments,
            } => self.call_type(place, *function, arguments),
        }
    }

    fn binary_type(
        &mut self,
        place: Place,
        operator: BinaryOperator,
        left: ValueId,
        right: ValueId,
    ) -> Type {
        use BinaryOperator::{
            Add, Divide, Equal, Greater, GreaterEqual, Less, LessEqual, Multiply, NotEqual,
            Remainder, Subtract,
        };
        let (operands, result) = match operator {
            Add | Subtract | Multiply | Divide | Remainder => (Some(Type::I64), Type::I64),
            Less | LessEqual | Greater | GreaterEqual => (Some(Type::I64), Type::Bool),
            Equal | NotEqual => (None, Type::Bool),
        };
        let left_type = self.operand(place, left, operands);
        self.operand(place, right, operands.or(left_type));
        result
    }

    fn call_type(
        &mut self,
        place: Place,
        function: FunctionId,
        arguments: &[ValueId],
    ) -> Option<Type> {
        let callee = self.program.functions.get(function.0);
        let parameters = match callee {
            None => {
                self.report(place, Problem::UnknownFunction(function));
                &[]
            }
            Some(callee) if callee.parameter_count != arguments.len() => {
                let problem = Problem::WrongArgumentCount {
                    expected: callee.parameter_count,
                    found: arguments.len(),
                };
                self.report(place, problem);
                &[]
            }
            Some(callee) => callee.parameters(),
        };
        for (index, argument) in arguments.iter().enumerate() {
            self.operand(place, *argument, parameters.get(index).copied());
        }
        callee.map(|callee| callee.return_type)
    }
}

//! Random programs that the checker accepts, lowered and run both ways.

use super::*;
use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Integer,
    Boolean,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Integer => "i64",
            Kind::Boolean => "Bool",
        }
    }
}

struct Signature {
    name: String,
    parameters: Vec<Kind>,
    returns: Kind,
}

#[derive(Clone)]
struct Variable {
    name: String,
    kind: Kind,
    /// A `let mut` that the generator may assign to. The counter of a loop
    /// is a `let mut` too, but only the loop itself changes it.
    is_assignable: bool,
    /// Whether an inner block may declare the name again.
    may_be_shadowed: bool,
}

/// The variables in scope, a list for each open block.
type Scopes = Vec<Vec<Variable>>;

struct Generator {
    random: Random,
    names: usize,
    functions: Vec<Signature>,
}

const DEEPEST_EXPRESSION: usize = 4;
const DEEPEST_BLOCK: usize = 3;

impl Generator {
    fn kind(&mut self) -> Kind {
        if self.random.chance(3) {
            Kind::Boolean
        } else {
            Kind::Integer
        }
    }

    fn fresh(&mut self, prefix: &str) -> String {
        self.names += 1;
        format!("{prefix}{}", self.names)
    }

    fn program(&mut self) -> String {
        let mut text = String::new();
        for _ in 0..self.random.below(4) {
            let name = self.fresh("f");
            let parameters = (0..self.random.below(4)).map(|_| self.kind()).collect();
            let returns = self.kind();
            self.function(
                &mut text,
                Signature {
                    name,
                    parameters,
                    returns,
                },
            );
        }
        let main = Signature {
            name: "main".to_owned(),
            parameters: Vec::new(),
            returns: Kind::Integer,
        };
        self.function(&mut text, main);
        text
    }

    /// Writes a function that may call the functions written before it.
    fn function(&mut self, text: &mut String, signature: Signature) {
        let mut scope = Vec::new();
        let mut parameters = Vec::new();
        for kind in &signature.parameters {
            let name = self.fresh("p");
            parameters.push(format!("{name}: {}", kind.name()));
            scope.push(Variable {
                name,
                kind: *kind,
                is_assignable: false,
                may_be_shadowed: true,
            });
        }
        let returns = signature.returns;
        writeln!(
            text,
            "fn {}({}) -> {} {{",
            signature.name,
            parameters.join(", "),
            returns.name()
        )
        .unwrap();
        let mut scopes = vec![scope];
        self.statements(text, &mut scopes, returns);
        let value = self.expression(&scopes, returns, 0);
        writeln!(text, "return {value}\n}}").unwrap();
        self.functions.push(signature);
    }

    fn statements(&mut self, text: &mut String, scopes: &mut Scopes, returns: Kind) {
        for _ in 0..self.random.below(5) {
            self.statement(text, scopes, returns);
        }
    }

    fn block(&mut self, text: &mut String, scopes: &mut Scopes, returns: Kind) {
        text.push_str("{\n");
        scopes.push(Vec::new());
        self.statements(text, scopes, returns);
        scopes.pop();
        text.push_str("}\n");
    }

    fn statement(&mut self, text: &mut String, scopes: &mut Scopes, returns: Kind) {
        let can_nest = scopes.len() <= DEEPEST_BLOCK;
        match self.random.below(12) {
            0..=3 => self.declaration(text, scopes),
            4..=5 => self.assignment(text, scopes),
            6..=7 if can_nest => self.branches(text, scopes, returns),
            8 if can_nest => self.counted_loop(text, scopes, returns),
            9 => self.call_statement(text, scopes),
            10 if self.random.chance(3) => {
                // What follows in the block is dead, and is still checked.
                let value = self.expression(scopes, returns, 0);
                writeln!(text, "return {value}").unwrap();
            }
            _ => self.declaration(text, scopes),
        }
    }

    fn declaration(&mut self, text: &mut String, scopes: &mut Scopes) {
        let kind = self.kind();
        let value = self.expression(scopes, kind, 0);
        let is_assignable = self.random.chance(2);
        let name = self.declared_name(scopes);
        let keyword = if is_assignable { "let mut" } else { "let" };
        let annotation = if self.random.chance(3) {
            format!(": {}", kind.name())
        } else {
            String::new()
        };
        writeln!(text, "{keyword} {name}{annotation} = {value}").unwrap();
        scopes.last_mut().expect("a scope").push(Variable {
            name,
            kind,
            is_assignable,
            may_be_shadowed: true,
        });
    }

    /// A new name, or sometimes the name of a variable of an outer block.
    fn declared_name(&mut self, scopes: &Scopes) -> String {
        let (inner, outer) = scopes.split_last().expect("a scope");
        let candidates: Vec<&Variable> = outer
            .iter()
            .flatten()
            .filter(|variable| variable.may_be_shadowed)
            .filter(|variable| inner.iter().all(|other| other.name != variable.name))
            .collect();
        if !candidates.is_empty() && self.random.chance(3) {
            candidates[self.random.below(candidates.len())].name.clone()
        } else {
            self.fresh("v")
        }
    }

    /// The variable each name means here: the innermost declaration.
    fn visible(scopes: &Scopes) -> Vec<&Variable> {
        let mut found: Vec<&Variable> = Vec::new();
        for variable in scopes.iter().rev().flat_map(|scope| scope.iter().rev()) {
            if found.iter().all(|other| other.name != variable.name) {
                found.push(variable);
            }
        }
        found
    }

    fn assignment(&mut self, text: &mut String, scopes: &mut Scopes) {
        let targets: Vec<Variable> = Self::visible(scopes)
            .into_iter()
            .filter(|variable| variable.is_assignable)
            .cloned()
            .collect();
        if targets.is_empty() {
            return self.declaration(text, scopes);
        }
        let target = &targets[self.random.below(targets.len())];
        let value = self.expression(scopes, target.kind, 0);
        writeln!(text, "{} = {value}", target.name).unwrap();
    }

    fn branches(&mut self, text: &mut String, scopes: &mut Scopes, returns: Kind) {
        let condition = self.expression(scopes, Kind::Boolean, 0);
        write!(text, "if {condition} ").unwrap();
        self.block(text, scopes, returns);
        for _ in 0..self.random.below(3) {
            let condition = self.expression(scopes, Kind::Boolean, 0);
            text.truncate(text.trim_end().len());
            write!(text, " else if {condition} ").unwrap();
            self.block(text, scopes, returns);
        }
        if self.random.chance(2) {
            text.truncate(text.trim_end().len());
            text.push_str(" else ");
            self.block(text, scopes, returns);
        }
    }

    /// A loop that ends: its counter goes up once each time round and
    /// nothing else assigns to it.
    fn counted_loop(&mut self, text: &mut String, scopes: &mut Scopes, returns: Kind) {
        let counter = self.fresh("c");
        let rounds = self.random.below(4);
        writeln!(text, "let mut {counter} = 0").unwrap();
        scopes.last_mut().expect("a scope").push(Variable {
            name: counter.clone(),
            kind: Kind::Integer,
            is_assignable: false,
            may_be_shadowed: false,
        });
        let more = if self.random.chance(2) {
            let condition = self.expression(scopes, Kind::Boolean, 1);
            format!(" && {condition}")
        } else {
            String::new()
        };
        writeln!(text, "while {counter} < {rounds}{more} {{").unwrap();
        scopes.push(Vec::new());
        self.statements(text, scopes, returns);
        scopes.pop();
        writeln!(text, "{counter} = {counter} + 1\n}}").unwrap();
    }

    fn call_statement(&mut self, text: &mut String, scopes: &mut Scopes) {
        if self.functions.is_empty() {
            return self.declaration(text, scopes);
        }
        let index = self.random.below(self.functions.len());
        let call = self.call(scopes, index, 1);
        writeln!(text, "{call}").unwrap();
    }

    fn call(&mut self, scopes: &Scopes, index: usize, depth: usize) -> String {
        let kinds = self.functions[index].parameters.clone();
        let arguments: Vec<String> = kinds
            .into_iter()
            .map(|kind| self.expression(scopes, kind, depth + 1))
            .collect();
        format!("{}({})", self.functions[index].name, arguments.join(", "))
    }

    /// A call of a function that returns `kind`, if there is one.
    fn call_returning(&mut self, scopes: &Scopes, kind: Kind, depth: usize) -> Option<String> {
        let fitting: Vec<usize> = (0..self.functions.len())
            .filter(|index| self.functions[*index].returns == kind)
            .collect();
        if fitting.is_empty() {
            return None;
        }
        let index = fitting[self.random.below(fitting.len())];
        Some(self.call(scopes, index, depth))
    }

    fn variable(&mut self, scopes: &Scopes, kind: Kind) -> Option<String> {
        let fitting: Vec<&Variable> = Self::visible(scopes)
            .into_iter()
            .filter(|variable| variable.kind == kind)
            .collect();
        if fitting.is_empty() {
            return None;
        }
        Some(fitting[self.random.below(fitting.len())].name.clone())
    }

    fn expression(&mut self, scopes: &Scopes, kind: Kind, depth: usize) -> String {
        match kind {
            Kind::Integer => self.integer(scopes, depth),
            Kind::Boolean => self.boolean(scopes, depth),
        }
    }

    fn integer_literal(&mut self) -> String {
        match self.random.below(12) {
            0 => "0".to_owned(),
            1 => "1".to_owned(),
            2 => "-1".to_owned(),
            3 => "9223372036854775807".to_owned(),
            4 => "(-9223372036854775807 - 1)".to_owned(),
            _ => self.random.below(9).to_string(),
        }
    }

    fn integer(&mut self, scopes: &Scopes, depth: usize) -> String {
        let choice = if depth >= DEEPEST_EXPRESSION {
            self.random.below(4)
        } else {
            self.random.below(14)
        };
        let deeper = depth + 1;
        match choice {
            0..=1 => self.integer_literal(),
            2..=3 => self
                .variable(scopes, Kind::Integer)
                .unwrap_or_else(|| self.integer_literal()),
            4..=8 => {
                let operator = ["+", "-", "*", "/", "%"][self.random.below(5)];
                let left = self.integer(scopes, deeper);
                let right = self.integer(scopes, deeper);
                format!("{left} {operator} {right}")
            }
            9 => format!("-{}", self.integer(scopes, deeper)),
            10 => format!("({})", self.integer(scopes, deeper)),
            _ => self
                .call_returning(scopes, Kind::Integer, deeper)
                .unwrap_or_else(|| self.integer_literal()),
        }
    }

    fn boolean(&mut self, scopes: &Scopes, depth: usize) -> String {
        let choice = if depth >= DEEPEST_EXPRESSION {
            self.random.below(4)
        } else {
            self.random.below(16)
        };
        let deeper = depth + 1;
        let literal = |random: &mut Random| ["true", "false"][random.below(2)].to_owned();
        match choice {
            0..=1 => literal(&mut self.random),
            2..=3 => self
                .variable(scopes, Kind::Boolean)
                .unwrap_or_else(|| literal(&mut self.random)),
            4..=6 => {
                let operator = ["<", "<=", ">", ">=", "==", "!="][self.random.below(6)];
                let left = self.integer(scopes, deeper);
                let right = self.integer(scopes, deeper);
                format!("{left} {operator} {right}")
            }
            7 => {
                // Parentheses, because the grammar does not chain equality.
                let operator = ["==", "!="][self.random.below(2)];
                let left = self.boolean(scopes, deeper);
                let right = self.boolean(scopes, deeper);
                format!("({left}) {operator} ({right})")
            }
            8..=11 => {
                let operator = ["&&", "||"][self.random.below(2)];
                let left = self.boolean(scopes, deeper);
                let right = self.boolean(scopes, deeper);
                format!("({left} {operator} {right})")
            }
            12 => format!("!({})", self.boolean(scopes, deeper)),
            13 => format!("({})", self.boolean(scopes, deeper)),
            _ => self
                .call_returning(scopes, Kind::Boolean, deeper)
                .unwrap_or_else(|| literal(&mut self.random)),
        }
    }
}

/// `count` programs of this generator from `seed`, for the tests of later
/// stages: the bound of ADR-0009 is held on them in
/// `compiler/codegen/x86_64/density.rs`.
pub(crate) fn programs(seed: u64, count: usize) -> Vec<String> {
    let mut generator = Generator {
        random: Random(seed),
        names: 0,
        functions: Vec::new(),
    };
    (0..count)
        .map(|_| {
            generator.functions.clear();
            generator.program()
        })
        .collect()
}

#[test]
fn random_programs_end_the_same_way_from_the_source_and_from_the_ir() {
    const STEPS: u64 = 200_000;
    let mut generator = Generator {
        random: Random(0x5EED_1234_ABCD_0001),
        names: 0,
        functions: Vec::new(),
    };
    let (mut returned, mut by_zero, mut overflow, mut unfinished) = (0, 0, 0, 0);
    let (mut blocks, mut most_blocks) = (0, 0);
    for _ in 0..4_000 {
        generator.functions.clear();
        let source = generator.program();
        let tree = parsed(&source);
        let program = lowered_tree(&tree, &source).program;
        let expected = reference::run(&tree, STEPS);
        let found = run(&program, STEPS);
        match (expected, found) {
            // The two count steps differently, so one may stop early.
            _ if !expected.is_finished() || !found.is_finished() => unfinished += 1,
            _ => assert_eq!(
                found, expected,
                "the IR and the source disagree\n{source}\n{program}"
            ),
        }
        match found {
            Outcome::Returned(_) => returned += 1,
            Outcome::DivisionByZero => by_zero += 1,
            Outcome::DivisionOverflow => overflow += 1,
            Outcome::OutOfSteps | Outcome::TooDeep => {}
        }
        let count: usize = program
            .functions
            .iter()
            .map(|function| function.blocks.len())
            .sum();
        blocks += count;
        most_blocks = most_blocks.max(count);
    }
    // Floors well below what this seed gives (2,635; 1,345; 20; 0; 135,069
    // blocks, 285 in the largest program), so that a change to the
    // generator that empties the test is noticed.
    assert!(returned >= 2_000, "only {returned} programs returned");
    assert!(by_zero >= 800, "only {by_zero} programs divided by zero");
    assert!(overflow >= 5, "only {overflow} programs overflowed");
    assert!(unfinished <= 200, "{unfinished} programs did not finish");
    assert!(blocks >= 80_000, "only {blocks} blocks in all");
    assert!(
        most_blocks >= 100,
        "the largest program has {most_blocks} blocks"
    );
}

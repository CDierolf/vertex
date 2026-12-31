//! `orchestration/release-build.sh --check FILE` says whether FILE is the
//! statically linked command, entered at `vertex_entry` (ADR-0015,
//! condition 2): no program interpreter, no shared library, and the entry
//! address of the file at the one function of that name.
//!
//! The check is what stands between a file built without the recipe's flags
//! and a release, so each case here is a file it must refuse, made by hand
//! and one property away from one it takes. The messages were written before
//! the script. Whether the file the recipe builds passes is for the recipe,
//! which checks what it built; here the command under test is taken when a
//! run was given that file, and refused when it is the one Cargo builds.

mod common;

use common::{Run, Scratch, command_under_test, copy_while_none_starts, given_command, output_of};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

/// Where the hand-made file puts each of its parts, by offset, which is its
/// address too: the one `PT_LOAD` maps the file at 0.
const SEGMENTS: usize = 0x40;
const INTERPRETER: usize = 0x100;
const DYNAMIC: usize = 0x140;
const LIBRARIES: usize = 0x180;
const SYMBOLS: usize = 0x1c0;
const NAMES: usize = 0x240;
const SECTION_NAMES: usize = 0x2c0;
const SECTIONS: usize = 0x300;
const END: usize = SECTIONS + 6 * 64;

/// The types of a symbol: a function, an object.
const FUNCTION: u8 = 2;
const OBJECT: u8 = 1;

/// A file with only what the check reads.
struct Elf {
    /// 2 for 64 bits, 1 for 32.
    class: u8,
    /// 3 for a position-independent executable, 2 for one that is not, 1
    /// for an object file.
    kind: u16,
    /// 62 for x86-64, 183 for AArch64.
    machine: u16,
    entry: u64,
    interpreter: bool,
    library: bool,
    symbols: Vec<(&'static str, u8, u64)>,
}

impl Default for Elf {
    /// The shape of the statically linked command.
    fn default() -> Self {
        Self {
            class: 2,
            kind: 3,
            machine: 62,
            entry: 0x200,
            interpreter: false,
            library: false,
            symbols: vec![
                ("_start", FUNCTION, 0x220),
                ("vertex_entry", FUNCTION, 0x200),
            ],
        }
    }
}

/// A count or an offset inside the file, as the 32 bits a table holds.
fn number(value: usize) -> u32 {
    u32::try_from(value).expect("the file is small")
}

/// Writes `bytes` at `offset`.
fn put(file: &mut [u8], offset: usize, bytes: &[u8]) {
    file[offset..offset + bytes.len()].copy_from_slice(bytes);
}

/// One entry of the table of segments.
fn segment(kind: u32, flags: u32, offset: usize, length: usize) -> Vec<u8> {
    let (offset, length) = (offset as u64, length as u64);
    let mut entry = Vec::new();
    entry.extend(kind.to_le_bytes());
    entry.extend(flags.to_le_bytes());
    for value in [offset, offset, offset, length, length, 1] {
        entry.extend(value.to_le_bytes());
    }
    entry
}

/// One entry of the table of sections. `locals` is a table of symbols' count
/// of local ones, the first, empty one included; 0 for any other section.
/// The address is the offset, and `link` the section of the names.
fn section(
    (name, kind, link): (u32, u32, u32),
    (offset, length): (usize, usize),
    locals: usize,
) -> Vec<u8> {
    let each: u64 = match kind {
        2 => 24,
        6 => 16,
        _ => 0,
    };
    let mut entry = Vec::new();
    entry.extend(name.to_le_bytes());
    entry.extend(kind.to_le_bytes());
    for value in [2, offset as u64, offset as u64, length as u64] {
        entry.extend(value.to_le_bytes());
    }
    entry.extend(link.to_le_bytes());
    entry.extend(number(locals).to_le_bytes());
    entry.extend(1u64.to_le_bytes());
    entry.extend(each.to_le_bytes());
    entry
}

impl Elf {
    fn header(&self) -> Vec<u8> {
        let mut header = vec![0x7f, b'E', b'L', b'F', self.class, 1, 1, 0];
        header.extend([0; 8]);
        header.extend(self.kind.to_le_bytes());
        header.extend(self.machine.to_le_bytes());
        header.extend(1u32.to_le_bytes());
        for value in [self.entry, SEGMENTS as u64, SECTIONS as u64] {
            header.extend(value.to_le_bytes());
        }
        header.extend(0u32.to_le_bytes());
        let segments = 1 + u16::from(self.interpreter) + u16::from(self.library);
        let sections = if self.library { 6 } else { 4 };
        for value in [64, 56, segments, 64, sections, 3] {
            header.extend(value.to_le_bytes());
        }
        header
    }

    fn segments(&self) -> Vec<Vec<u8>> {
        let mut segments = vec![segment(1, 5, 0, END)];
        if self.interpreter {
            segments.push(segment(3, 4, INTERPRETER, 28));
        }
        if self.library {
            segments.push(segment(2, 6, DYNAMIC, 64));
        }
        segments
    }

    /// The symbols and their names, as the two tables hold them.
    fn symbols(&self) -> (Vec<u8>, Vec<u8>) {
        let (mut symbols, mut names) = (vec![0; 24], vec![0]);
        for (name, kind, address) in &self.symbols {
            symbols.extend(number(names.len()).to_le_bytes());
            symbols.extend([*kind, 2, 1, 0]);
            symbols.extend(address.to_le_bytes());
            symbols.extend(16u64.to_le_bytes());
            names.extend(name.as_bytes());
            names.push(0);
        }
        (symbols, names)
    }

    fn bytes(&self) -> Vec<u8> {
        let mut file = vec![0; END];
        put(&mut file, 0, &self.header());
        put(&mut file, SEGMENTS, &self.segments().concat());
        put(&mut file, INTERPRETER, b"/lib64/ld-linux-x86-64.so.2\0");
        // DT_NEEDED, DT_STRTAB, DT_STRSZ, DT_NULL.
        for (at, (tag, value)) in [(1, 1), (5, LIBRARIES), (10, 11), (0, 0)]
            .iter()
            .enumerate()
        {
            put(&mut file, DYNAMIC + 16 * at, &u64::to_le_bytes(*tag));
            put(
                &mut file,
                DYNAMIC + 16 * at + 8,
                &(*value as u64).to_le_bytes(),
            );
        }
        put(&mut file, LIBRARIES, b"\0libc.so.6\0");
        let (symbols, names) = self.symbols();
        put(&mut file, SYMBOLS, &symbols);
        put(&mut file, NAMES, &names);
        put(
            &mut file,
            SECTION_NAMES,
            b"\0.symtab\0.strtab\0.shstrtab\0.dynamic\0",
        );
        let sections = [
            vec![0; 64],
            section((1, 2, 2), (SYMBOLS, symbols.len()), 1 + self.symbols.len()),
            section((9, 3, 0), (NAMES, names.len()), 0),
            section((17, 3, 0), (SECTION_NAMES, 36), 0),
            // `.dynamic`, and its names under the name `.strtab`; the header
            // counts these two only for a file that needs a library.
            section((27, 6, 5), (DYNAMIC, 64), 0),
            section((9, 3, 0), (LIBRARIES, 11), 0),
        ];
        put(&mut file, SECTIONS, &sections.concat());
        file
    }
}

/// What the check says of `file`.
fn check(file: &Path) -> Run {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orchestration/release-build.sh");
    Run::of(output_of(Command::new(script).arg("--check").arg(file)))
}

/// Requires the check to take `file` and name the address of its entry.
fn assert_taken(file: &Path, entry: &str) {
    let run = check(file);
    let expected = format!(
        "check: {}: linked statically, and entered at vertex_entry, {entry}\n",
        file.display()
    );
    assert_eq!(
        (run.status, String::from_utf8_lossy(&run.stdout)),
        (Some(0), expected.into()),
        "{run:?}"
    );
    assert!(run.stderr.is_empty(), "{run:?}");
}

/// Requires the check to refuse `file` with these findings and no other.
fn assert_refused(file: &Path, findings: &[&str]) {
    let run = check(file);
    let expected: Vec<String> = findings
        .iter()
        .map(|finding| format!("check: {}: {finding}", file.display()))
        .collect();
    assert_eq!((run.status, run.lines()), (Some(1), expected), "{run:?}");
    assert!(run.stdout.is_empty(), "{run:?}");
}

#[test]
fn a_file_of_the_shape_of_the_statically_linked_command_is_taken() {
    // The control: without it a check that refuses every hand-made file
    // would pass the tests below.
    let scratch = Scratch::new();
    assert_taken(&scratch.write("a", Elf::default().bytes()), "0x200");
    let not_pie = Elf {
        kind: 2,
        ..Elf::default()
    };
    assert_taken(&scratch.write("b", not_pie.bytes()), "0x200");
}

#[test]
fn a_file_linked_dynamically_is_refused() {
    let scratch = Scratch::new();
    let interpreter = Elf {
        interpreter: true,
        ..Elf::default()
    };
    assert_refused(
        &scratch.write("a", interpreter.bytes()),
        &["it names a program interpreter (PT_INTERP)"],
    );
    let library = Elf {
        library: true,
        ..Elf::default()
    };
    assert_refused(
        &scratch.write("b", library.bytes()),
        &["it needs a shared library: libc.so.6"],
    );
}

/// Requires that a file one property away from the command is refused where
/// any one call of `tool` fails: `silently`, or after it did its work. Gives
/// how many calls the check makes of it.
fn assert_refused_when_a_call_fails(file: &Path, tool: &str) -> usize {
    let scratch = Scratch::new();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orchestration/release-build.sh");
    let calls = scratch.write("calls", b"");
    let stand_in = scratch.write(
        "stand-in",
        format!(
            "#!/bin/sh\necho call >>\"$CALLS\"\nn=$(wc -l <\"$CALLS\")\n\
             [ \"$n\" = \"$FAILS\" ] && [ \"$HOW\" = silently ] && exit 2\n\
             PATH=/usr/bin:/bin {tool} \"$@\"\nstatus=$?\n\
             [ \"$n\" != \"$FAILS\" ] || exit 2\nexit \"$status\"\n"
        ),
    );
    std::fs::set_permissions(&stand_in, PermissionsExt::from_mode(0o755)).expect("executable");
    copy_while_none_starts(&stand_in, &scratch.join(tool));
    let path = format!("{}:/usr/bin:/bin", scratch.path().display());
    let run = |fails: usize, how: &str| {
        std::fs::write(&calls, "").expect("the count of the calls");
        let run = Run::of(output_of(
            Command::new(&script)
                .arg("--check")
                .arg(file)
                .env("PATH", &path)
                .env("CALLS", &calls)
                .env("FAILS", fails.to_string())
                .env("HOW", how),
        ));
        assert_eq!(
            run.status,
            Some(1),
            "call {fails} of {tool}, {how}: {run:?}"
        );
        assert!(run.stdout.is_empty(), "call {fails} of {tool}: {run:?}");
        std::fs::read_to_string(&calls)
            .expect("the calls")
            .lines()
            .count()
    };
    let made = run(0, "silently");
    for fails in 1..=made {
        run(fails, "silently");
        run(fails, "after its work");
    }
    made
}

#[test]
fn a_tool_that_fails_once_does_not_make_a_wrong_file_right() {
    // A `grep` that fails is not a `grep` that finds nothing (R121-4).
    let scratch = Scratch::new();
    let interpreter = Elf {
        interpreter: true,
        ..Elf::default()
    };
    let library = Elf {
        library: true,
        ..Elf::default()
    };
    let elsewhere = Elf {
        entry: 0x220,
        ..Elf::default()
    };
    for (name, wrong) in [("a", interpreter), ("b", library), ("c", elsewhere)] {
        let file = scratch.write(name, wrong.bytes());
        for tool in ["grep", "sed", "awk", "readelf"] {
            let made = assert_refused_when_a_call_fails(&file, tool);
            assert!(made > 0, "the check of {name} makes no call of {tool}");
        }
    }
}

#[test]
fn a_file_entered_elsewhere_is_refused() {
    let scratch = Scratch::new();
    let elsewhere = Elf {
        entry: 0x220,
        ..Elf::default()
    };
    assert_refused(
        &scratch.write("a", elsewhere.bytes()),
        &["its entry address is 0x220, and vertex_entry is at 0x200"],
    );
    // What rust-lld leaves where it finds no symbol of that name (V8a).
    let zero = Elf {
        entry: 0,
        symbols: vec![("vertex_entry", FUNCTION, 0)],
        ..Elf::default()
    };
    assert_refused(
        &scratch.write("b", zero.bytes()),
        &["its entry address is 0"],
    );
}

#[test]
fn a_file_without_exactly_one_function_of_that_name_is_refused() {
    let scratch = Scratch::new();
    for (symbols, found) in [
        (vec![], 0),
        (vec![("_start", FUNCTION, 0x200)], 0),
        (vec![("vertex_entry_", FUNCTION, 0x200)], 0),
        (vec![("a_vertex_entry", FUNCTION, 0x200)], 0),
        (vec![("vertex_entry", OBJECT, 0x200)], 0),
        (
            vec![
                ("vertex_entry", FUNCTION, 0x200),
                ("vertex_entry", FUNCTION, 0x200),
            ],
            2,
        ),
    ] {
        let file = Elf {
            symbols,
            ..Elf::default()
        };
        assert_refused(
            &scratch.write("a", file.bytes()),
            &[&format!(
                "its symbol table holds {found} function(s) vertex_entry, not 1"
            )],
        );
    }
}

#[test]
fn what_is_no_x86_64_executable_is_refused() {
    let scratch = Scratch::new();
    let another = "not a 64-bit ELF executable for x86-64";
    for file in [
        Elf {
            machine: 183,
            ..Elf::default()
        },
        Elf {
            class: 1,
            ..Elf::default()
        },
        Elf {
            kind: 1,
            ..Elf::default()
        },
    ] {
        assert_refused(&scratch.write("a", file.bytes()), &[another]);
    }
    assert_refused(&scratch.write("b", b"#!/bin/sh\nexit 0\n"), &[another]);
    assert_refused(&scratch.write("c", b""), &[another]);
    // Its header alone: the tables it names are not there.
    let cut = &Elf::default().bytes()[..64];
    let run = check(&scratch.write("d", cut));
    assert_eq!(run.status, Some(1), "{run:?}");
    assert!(
        run.lines()[0].contains(": readelf cannot read its tables: "),
        "{run:?}"
    );
    assert_refused(&scratch.directory("e"), &["not a regular file"]);
    assert_refused(&scratch.join("missing"), &["not a regular file"]);
}

#[test]
fn the_command_under_test_is_taken_only_as_the_recipe_links_it() {
    let run = check(command_under_test());
    if given_command().is_some() {
        assert_eq!(run.status, Some(0), "{run:?}");
        return;
    }
    // Cargo's own build: an interpreter, shared libraries and no entry.
    assert_eq!(run.status, Some(1), "{run:?}");
    let lines = run.lines().join("\n");
    for finding in [
        "it names a program interpreter (PT_INTERP)",
        "it needs a shared library: libc.so.6",
        "its symbol table holds 0 function(s) vertex_entry, not 1",
    ] {
        assert!(lines.contains(finding), "{finding}: {run:?}");
    }
}

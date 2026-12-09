//! `vertex build <source> -o <output>` when it succeeds, and when the
//! program is rejected (section 6.1, ADR-0006 O1 to O3 and O7).

mod common;

use common::{INVALID_TOKEN, RETURNS_7, Scratch, execute, mode_of, run_in, shell_in};
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, symlink};
use vertex_compiler::codegen::elf::executable;
use vertex_compiler::ir::lower::lower;
use vertex_compiler::ir::verify;
use vertex_compiler::{lexer, parser, semantic};

/// The executable of `source`, made by calling the compiler library in this
/// process: what the command must write.
fn library_image(source: &[u8]) -> Vec<u8> {
    let tokens = lexer::lex(source).expect("lexed");
    let tree = parser::parse(&tokens).expect("parsed");
    let checked = semantic::check(&tree).expect("checked");
    let lowered = lower(&checked);
    executable(verify(&lowered.program).expect("verified")).expect("an executable")
}

#[test]
fn the_factorial_example_builds_and_exits_with_120() {
    let scratch = Scratch::new();
    let example = common::factorial_example();

    let run = run_in(
        scratch.path(),
        [
            OsStr::new("build"),
            example.as_os_str(),
            OsStr::new("-o"),
            OsStr::new("factorial"),
        ],
    );

    run.assert_success("build examples/factorial.vtx");
    let output = scratch.join("factorial");
    assert_eq!(execute(&output), Some(120));
    let source = fs::read(&example).expect("the example");
    assert_eq!(
        fs::read(&output).expect("the output"),
        library_image(&source)
    );
    assert_eq!(scratch.listing(), [("factorial".into(), 'f')]);
}

#[test]
fn the_same_source_gives_the_same_bytes_twice() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);

    run_in(scratch.path(), ["build", "a.vtx", "-o", "one"]).assert_success("first");
    run_in(scratch.path(), ["build", "a.vtx", "-o", "two"]).assert_success("second");

    let one = fs::read(scratch.join("one")).expect("one");
    assert_eq!(one, fs::read(scratch.join("two")).expect("two"));
    assert_eq!(one, library_image(RETURNS_7.as_bytes()));
    assert_eq!(execute(&scratch.join("one")), Some(7));
}

#[test]
fn the_output_is_executable_subject_to_the_umask() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    for (umask, mode) in [
        ("022", 0o755),
        ("077", 0o700),
        ("027", 0o750),
        ("000", 0o777),
    ] {
        let output = format!("out-{umask}");

        shell_in(
            scratch.path(),
            &format!("umask {umask}; exec \"$VERTEX\" build a.vtx -o {output}"),
        )
        .assert_success(&format!("umask {umask}"));

        assert_eq!(mode_of(&scratch.join(&output)), mode, "umask {umask}");
    }
}

#[test]
fn an_existing_output_is_replaced_by_a_new_file_not_rewritten() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    let output = scratch.write("out", b"the old output");
    fs::hard_link(&output, scratch.join("kept")).expect("a second name for the old file");
    let old_inode = fs::metadata(&output).expect("metadata").ino();

    run_in(scratch.path(), ["build", "a.vtx", "-o", "out"]).assert_success("over a file");

    assert_eq!(
        fs::read(&output).expect("out"),
        library_image(RETURNS_7.as_bytes())
    );
    assert_ne!(fs::metadata(&output).expect("metadata").ino(), old_inode);
    // Nothing was written through the output path into the old file.
    assert_eq!(
        fs::read(scratch.join("kept")).expect("kept"),
        b"the old output"
    );
    assert_eq!(
        scratch.listing(),
        [
            ("a.vtx".into(), 'f'),
            ("kept".into(), 'f'),
            ("out".into(), 'f')
        ]
    );
}

#[test]
fn an_output_path_that_is_a_link_is_replaced_and_its_target_is_left_alone() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    scratch.write("target", b"the target");
    symlink("target", scratch.join("out")).expect("a link");

    run_in(scratch.path(), ["build", "a.vtx", "-o", "out"]).assert_success("over a link");

    let metadata = fs::symlink_metadata(scratch.join("out")).expect("out");
    assert!(metadata.file_type().is_file(), "{metadata:?}");
    assert_eq!(
        fs::read(scratch.join("target")).expect("target"),
        b"the target"
    );
}

#[test]
fn a_rejected_program_leaves_an_existing_output_as_it_was() {
    let scratch = Scratch::new();
    scratch.write("bad.vtx", INVALID_TOKEN);
    let output = scratch.write("out", b"the old output");
    let inode = fs::metadata(&output).expect("metadata").ino();
    let before = scratch.listing();

    let run = run_in(scratch.path(), ["build", "bad.vtx", "-o", "out"]);

    run.assert_rejected("bad.vtx", (2, 14), "invalid-token", "a rejected build");
    assert_eq!(fs::read(&output).expect("out"), b"the old output");
    assert_eq!(fs::metadata(&output).expect("metadata").ino(), inode);
    assert_eq!(scratch.listing(), before);
}

#[test]
fn a_rejected_program_creates_no_file() {
    let scratch = Scratch::new();
    scratch.write("bad.vtx", INVALID_TOKEN);

    run_in(scratch.path(), ["build", "bad.vtx", "-o", "out"]).assert_rejected(
        "bad.vtx",
        (2, 14),
        "invalid-token",
        "no output",
    );

    assert_eq!(scratch.listing(), [("bad.vtx".into(), 'f')]);
}

#[test]
fn check_and_build_write_the_same_diagnostics() {
    let sources: [&[u8]; 6] = [
        b"fn main() -> i64 {\n    return 0\xff\n}\n",
        INVALID_TOKEN.as_bytes(),
        b"fn main() -> i64 {\n    return 0 @ 1 @ 2 _ 3 & 4\n}\n",
        b"fn main() -> i64 {\n    return\n}\n",
        b"fn main() -> i64 {\n    let x = y\n    let x = 1\n    return z\n}\n",
        b"fn f() -> i64 {\n    return 0\n}\n",
    ];
    for source in sources {
        let scratch = Scratch::new();
        scratch.write("a.vtx", source);

        let checked = run_in(scratch.path(), ["check", "a.vtx"]);
        let built = run_in(scratch.path(), ["build", "a.vtx", "-o", "out"]);

        let what = String::from_utf8_lossy(source);
        checked.assert_status(1, &what);
        built.assert_status(1, &what);
        assert_eq!(checked.stderr, built.stderr, "{what}");
        assert_eq!(scratch.listing(), [("a.vtx".into(), 'f')], "{what}");
    }
}

#[test]
fn an_output_path_that_is_not_utf8_names_the_file_by_its_bytes() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    let name = OsStr::from_bytes(b"out-\xff\x1b");

    run_in(
        scratch.path(),
        [
            OsStr::new("build"),
            OsStr::new("a.vtx"),
            OsStr::new("-o"),
            name,
        ],
    )
    .assert_success("an output name of odd bytes");

    assert_eq!(execute(&scratch.join(name)), Some(7));
}

#[test]
fn an_absolute_output_path_in_another_directory_is_written_there() {
    let scratch = Scratch::new();
    scratch.write("a.vtx", RETURNS_7);
    let elsewhere = scratch.directory("elsewhere");
    let output = elsewhere.join("program");

    run_in(
        scratch.path(),
        [
            OsStr::new("build"),
            OsStr::new("a.vtx"),
            OsStr::new("-o"),
            output.as_os_str(),
        ],
    )
    .assert_success("an absolute output path");

    assert_eq!(execute(&output), Some(7));
    assert_eq!(
        scratch.listing(),
        [
            ("a.vtx".into(), 'f'),
            ("elsewhere".into(), 'd'),
            ("elsewhere/program".into(), 'f')
        ]
    );
}

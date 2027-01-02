//! Which executable the tests of the command start (ADR-0015, condition 2).
//!
//! `cargo test` builds a `vertex` of its own, linked dynamically and
//! without the entry point of ADR-0017, and gives its path to these tests at
//! compile time. The official command is another file, which
//! `orchestration/release-build.sh` builds and whose path the tests then
//! take from the environment. A test that named Cargo's own would pass on
//! it whatever the environment says, and nobody would see it. So one helper
//! names it, and every test asks that helper. That helper has a name too,
//! which only the tests that need the ordinary command use.
//!
//! One more rule on the same sources is here: where the tests get their
//! namespaces from.

mod common;

use common::{Run, Scratch, output_of};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The variable by which Cargo names its own `vertex`, in two parts, so that
/// this file does not hold it.
fn cargos_variable() -> String {
    ["CARGO_BIN", "_EXE"].concat()
}

/// Every file below `directory`.
fn files_below(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut directories = vec![directory.to_owned()];
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(&directory).expect("a directory of the tests") {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                directories.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files
}

/// The sources of the tests that hold `word`, by their path below `tests/`,
/// in order, and how often.
fn sources_that_hold(word: &str) -> Vec<(String, usize)> {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut holding: Vec<(String, usize)> = files_below(&tests)
        .into_iter()
        .filter_map(|path| {
            let text = fs::read_to_string(&path).expect("a source of the tests");
            let name = path.strip_prefix(&tests).expect("below tests/");
            let count = text.matches(word).count();
            (count > 0).then(|| (name.display().to_string(), count))
        })
        .collect();
    holding.sort();
    holding
}

#[test]
fn only_the_helper_names_the_command_cargo_builds() {
    assert_eq!(
        sources_that_hold(&cargos_variable()),
        [("common/mod.rs".to_owned(), 1)]
    );
}

#[test]
fn only_the_tests_that_need_the_ordinary_command_ask_for_it() {
    // Any other would pass on Cargo's command in a run that was given one:
    // `--test` sees that a test file says which command it was given, not
    // that it started no other besides. The regression test starts the
    // ordinary one as its control, and this file compares the two.
    let word = ["ordinary", "_command"].concat();

    let asking: Vec<String> = sources_that_hold(&word)
        .into_iter()
        .map(|(name, _)| name)
        .collect();

    assert_eq!(
        asking,
        [
            "command_under_test.rs",
            "common/mod.rs",
            "secure_execution.rs"
        ]
    );
}

/// `common::unshare` limits a core dump to one byte, and that the limit
/// arrives is tested in `start_recovers.rs`. A file that started `unshare`
/// itself would pass without it, and where the system has a crash handler
/// each command that a signal ends would start one, unseen (VTX-049,
/// C049-15). A new file that needs a namespace joins the list.
#[test]
fn every_namespace_of_the_tests_comes_from_the_helper_that_limits_a_core_dump() {
    let program = ["un", "share"].concat();

    for named in [format!("\"{program}\""), format!("/{program}\"")] {
        assert_eq!(sources_that_hold(&named), [], "{named} is started by name");
    }
    assert_eq!(
        sources_that_hold(&format!("{program}()")),
        [
            ("common/mod.rs".to_owned(), 1),
            ("secure_execution.rs".to_owned(), 1),
            ("start_cases/mod.rs".to_owned(), 1),
            ("start_namespace.rs".to_owned(), 1),
        ]
    );
}

#[test]
fn a_command_that_is_no_file_by_an_absolute_path_is_refused() {
    // This test binary again, with another environment, for one test. A
    // relative path would name another file in each test's own directory.
    let scratch = Scratch::new();
    let missing = scratch.join("missing");
    for named in [
        Path::new("vertex"),
        Path::new("Cargo.toml"),
        Path::new(""),
        &missing,
        scratch.path(),
    ] {
        let run = Run::of(output_of(
            Command::new(std::env::current_exe().expect("this test binary"))
                .args([
                    "--exact",
                    "the_command_under_test_is_the_one_the_environment_names",
                ])
                .current_dir(env!("CARGO_MANIFEST_DIR"))
                .env(common::COMMAND_VARIABLE, named),
        ));

        let said = String::from_utf8_lossy(&run.stdout);
        assert_eq!(run.status, Some(101), "{}: {run:?}", named.display());
        assert!(
            said.contains(&format!(
                "VERTEX_COMMAND must be the absolute path of a file: {}\n",
                named.display()
            )),
            "{}: {run:?}",
            named.display()
        );
    }
}

#[test]
fn the_command_under_test_is_the_one_the_environment_names() {
    let given = std::env::var_os(common::COMMAND_VARIABLE);

    let expected = given.map_or_else(|| common::ordinary_command().to_owned(), PathBuf::from);

    assert_eq!(common::command_under_test(), expected);
    assert_eq!(common::vertex().get_program(), expected.as_os_str());
}

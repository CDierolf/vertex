//! Which executable the tests of the command start (ADR-0015, condition 2).
//!
//! `cargo test` builds a `vertex` of its own, linked dynamically and
//! without the entry point of ADR-0017, and gives its path to these tests at
//! compile time. The official command is another file, which
//! `orchestration/release-build.sh` builds and whose path the tests then
//! take from the environment. A test that named Cargo's own would pass on
//! it whatever the environment says, and nobody would see it. So one helper
//! names it, and every test asks that helper.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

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

#[test]
fn only_the_helper_names_the_command_cargo_builds() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let variable = cargos_variable();

    let naming: Vec<(PathBuf, usize)> = files_below(&tests)
        .into_iter()
        .filter_map(|path| {
            let text = fs::read_to_string(&path).expect("a source of the tests");
            let count = text.matches(&variable).count();
            (count > 0).then_some((path, count))
        })
        .collect();

    assert_eq!(naming, [(tests.join("common/mod.rs"), 1)]);
}

#[test]
fn the_command_under_test_is_the_one_the_environment_names() {
    let given = std::env::var_os(common::COMMAND_VARIABLE);

    let expected = given.map_or_else(|| common::ordinary_command().to_owned(), PathBuf::from);

    assert_eq!(common::command_under_test(), expected);
    assert_eq!(common::vertex().get_program(), expected.as_os_str());
}

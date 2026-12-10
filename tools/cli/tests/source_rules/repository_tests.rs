//! What the walk of a repository reads and what it skips, on scratch
//! directories. Written by hand before the walk existed.

use super::repository::Repository;
use crate::common::{Scratch, permissions_are_enforced};
use std::fs;
use std::os::unix::fs::PermissionsExt;

/// A scratch directory holding `files`, each a path and its text.
fn tree(files: &[(&str, &str)]) -> Scratch {
    let scratch = Scratch::new();
    for (name, text) in files {
        let path = scratch.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("the directories of a scratch file");
        }
        fs::write(&path, text).expect("a scratch file");
    }
    scratch
}

#[test]
fn only_the_root_target_and_git_directories_are_skipped() {
    let scratch = tree(&[
        ("Cargo.toml", "[workspace]\n"),
        ("target/debug/x.rs", "unsafe"),
        (".git/y.rs", "unsafe"),
        ("compiler/target/mod.rs", "//! a04"),
        ("tools/cli/xfsz/target/z.rs", "//! z"),
        ("compiler/.git/w.rs", "//! w"),
        ("tools/cli/.cargo/config.toml", "[build]\n"),
        ("docs/Cargo.toml", "[package]\n"),
    ]);

    let repository = Repository::load(scratch.path());

    let sources: Vec<&str> = repository.sources.keys().map(String::as_str).collect();
    assert_eq!(
        sources,
        [
            "compiler/.git/w.rs",
            "compiler/target/mod.rs",
            "tools/cli/xfsz/target/z.rs"
        ]
    );
    let manifests: Vec<&str> = repository.manifests.keys().map(String::as_str).collect();
    assert_eq!(manifests, ["Cargo.toml", "docs/Cargo.toml"]);
    assert!(repository.paths.contains("tools/cli/.cargo/config.toml"));
    assert!(
        !repository
            .paths
            .iter()
            .any(|path| path.starts_with("target"))
    );
    assert_eq!(repository.walk_findings, []);
}

#[test]
fn a_link_is_read_where_it_points_inside_the_repository_and_refused_outside() {
    let scratch = tree(&[
        ("Cargo.toml", ""),
        ("b/real.txt", "pub fn f() {}\n"),
        ("target/t.rs", ""),
    ]);
    let outside = Scratch::new();
    outside.write("o.rs", "unsafe");
    scratch.directory("a");
    scratch.link("a/inside.rs", "../b/real.txt");
    scratch.link("a/dir", "../b");
    scratch.link("a/out.rs", outside.join("o.rs"));
    scratch.link("a/out", outside.path());
    scratch.link("a/built.rs", "../target/t.rs");
    scratch.link("a/dangling.rs", "../nowhere.rs");

    let repository = Repository::load(scratch.path());

    assert_eq!(
        repository.sources.get("a/inside.rs").map(String::as_str),
        Some("pub fn f() {}\n")
    );
    let mut refused: Vec<&str> = repository
        .walk_findings
        .iter()
        .map(|finding| finding.place.as_str())
        .collect();
    refused.sort_unstable();
    assert_eq!(
        refused,
        ["a/built.rs", "a/dangling.rs", "a/out", "a/out.rs"]
    );
}

#[test]
fn a_fifo_named_like_a_source_is_refused_without_being_opened() {
    let scratch = tree(&[("Cargo.toml", "")]);
    scratch.fifo("x.rs");

    let repository = Repository::load(scratch.path());

    let places: Vec<&str> = repository
        .walk_findings
        .iter()
        .map(|finding| finding.place.as_str())
        .collect();
    assert_eq!(places, ["x.rs"]);
}

#[test]
fn a_source_that_is_not_utf8_is_read_all_the_same() {
    let scratch = tree(&[("Cargo.toml", "")]);
    scratch.write("x.rs", b"\xff\xfe unsafe");

    let repository = Repository::load(scratch.path());

    let text = repository.sources.get("x.rs").expect("x.rs is read");
    assert!(text.ends_with(" unsafe"), "{text:?}");
}

#[test]
fn a_directory_that_cannot_be_read_is_a_finding() {
    let scratch = tree(&[("Cargo.toml", ""), ("locked/x.rs", "")]);
    if !permissions_are_enforced(&scratch) {
        return;
    }
    fs::set_permissions(scratch.join("locked"), fs::Permissions::from_mode(0o000)).expect("chmod");

    let repository = Repository::load(scratch.path());

    let places: Vec<&str> = repository
        .walk_findings
        .iter()
        .map(|finding| finding.place.as_str())
        .collect();
    assert_eq!(places, ["locked"]);
}

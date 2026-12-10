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

// The cases below were added after the mutation check of pull request #61:
// each fails on a mutation of the walk that the cases above let through.

/// The places of the walk's findings, sorted.
fn refused(repository: &Repository) -> Vec<String> {
    let mut places: Vec<String> = repository
        .walk_findings
        .iter()
        .map(|finding| finding.place.clone())
        .collect();
    places.sort_unstable();
    places
}

#[test]
fn only_files_named_rs_and_cargo_toml_are_read() {
    let scratch = tree(&[
        ("Cargo.toml", "[workspace]\n"),
        ("librs", "unsafe"),
        ("a/xrs", "unsafe"),
        ("a/fooCargo.toml", "[package]\n"),
        ("a/Cargo.toml.txt", "[package]\n"),
        ("a/b.rs", "pub fn f() {}\n"),
    ]);

    let repository = Repository::load(scratch.path());

    let sources: Vec<&str> = repository.sources.keys().map(String::as_str).collect();
    assert_eq!(sources, ["a/b.rs"]);
    let manifests: Vec<&str> = repository.manifests.keys().map(String::as_str).collect();
    assert_eq!(manifests, ["Cargo.toml"]);
    assert!(repository.paths.contains("librs"));
}

#[test]
fn a_file_that_cannot_be_read_or_examined_is_a_finding() {
    let scratch = tree(&[
        ("Cargo.toml", ""),
        ("closed.rs", "unsafe"),
        ("listed/x.rs", "unsafe"),
    ]);
    if !permissions_are_enforced(&scratch) {
        return;
    }
    fs::set_permissions(scratch.join("closed.rs"), fs::Permissions::from_mode(0o000))
        .expect("chmod");
    // Listed but not searchable: its names can be read, its entries not
    // examined.
    fs::set_permissions(scratch.join("listed"), fs::Permissions::from_mode(0o444)).expect("chmod");

    let repository = Repository::load(scratch.path());

    fs::set_permissions(scratch.join("listed"), fs::Permissions::from_mode(0o755))
        .expect("chmod back");
    assert_eq!(refused(&repository), ["closed.rs", "listed/x.rs"]);
    assert!(repository.sources.is_empty(), "{:?}", repository.sources);
}

#[test]
fn a_root_that_cannot_be_resolved_is_a_finding() {
    let scratch = Scratch::new();
    let missing = scratch.join("no such directory");

    let repository = Repository::load(&missing);

    assert_eq!(repository.walk_findings.len(), 1);
    assert_eq!(repository.walk_findings[0].place, "");
}

// The cases below are the reviewer of `6be7420`'s R61-3: every symbolic link
// below the root is refused, whatever it leads to.

#[test]
fn r61_3_s2_a_link_named_cargo_to_a_directory_inside_is_refused() {
    let scratch = tree(&[
        ("Cargo.toml", "[workspace]\n"),
        (
            "docs/probe-cfg/config.toml",
            "[build]\nrustflags = [\"--cap-lints=allow\"]\n",
        ),
    ]);
    scratch.link(".cargo", "docs/probe-cfg");

    let repository = Repository::load(scratch.path());

    assert_eq!(refused(&repository), [".cargo"]);
}

#[test]
fn every_symbolic_link_is_refused_and_nothing_is_read_through_one() {
    let scratch = tree(&[
        ("Cargo.toml", ""),
        ("b/real.rs", "pub fn f() {}\n"),
        ("b/Cargo.toml", "[package]\n"),
        ("target/t.rs", ""),
        (".git/g.rs", ""),
    ]);
    let outside = Scratch::new();
    outside.write("o.rs", "unsafe");
    scratch.directory("a");
    scratch.link("a/inside.rs", "../b/real.rs");
    scratch.link("a/dir", "../b");
    scratch.link("a/Cargo.toml", "../b/Cargo.toml");
    scratch.link("a/out.rs", outside.join("o.rs"));
    scratch.link("a/out", outside.path());
    scratch.link("a/built.rs", "../target/t.rs");
    scratch.link("a/kept.rs", "../.git/g.rs");
    scratch.link("a/dangling.rs", "../nowhere.rs");
    scratch.link("a/notes.txt", "../b/real.rs");

    let repository = Repository::load(scratch.path());

    assert_eq!(
        refused(&repository),
        [
            "a/Cargo.toml",
            "a/built.rs",
            "a/dangling.rs",
            "a/dir",
            "a/inside.rs",
            "a/kept.rs",
            "a/notes.txt",
            "a/out",
            "a/out.rs"
        ]
    );
    let sources: Vec<&str> = repository.sources.keys().map(String::as_str).collect();
    assert_eq!(sources, ["b/real.rs"]);
    let manifests: Vec<&str> = repository.manifests.keys().map(String::as_str).collect();
    assert_eq!(manifests, ["Cargo.toml", "b/Cargo.toml"]);
}

#[test]
fn a_name_that_is_not_utf8_is_refused_even_beside_the_name_it_reads_as() {
    // Found by the implementing step's survey of round four (w05c): the
    // walk read `a\xff.rs` under its lossy name, `a\u{fffd}.rs`, so beside a
    // file of that name it read the other file twice and this one never.
    use std::os::unix::ffi::OsStrExt;
    let scratch = tree(&[("Cargo.toml", ""), ("a\u{fffd}.rs", "//! The twin.\n")]);
    let name = std::ffi::OsStr::from_bytes(b"a\xff.rs");
    fs::write(scratch.join(name), "unsafe").expect("a file whose name is not UTF-8");
    let repository = Repository::load(scratch.path());
    assert_eq!(refused(&repository), ["a\u{fffd}.rs"]);
    assert_eq!(
        repository
            .walk_findings
            .iter()
            .map(|finding| finding.what.as_str())
            .collect::<Vec<_>>(),
        ["the walk: a name that is not UTF-8"]
    );
    assert_eq!(
        repository.sources.keys().collect::<Vec<_>>(),
        ["a\u{fffd}.rs"]
    );
}

// The cases below were added after the mutation check of `a156f5c`.

#[test]
fn a_link_that_leads_nowhere_is_refused_whatever_its_name() {
    let scratch = tree(&[("Cargo.toml", "")]);
    scratch.link("x.txt", "nowhere.txt");
    scratch.link(".cargo", "nowhere");

    let repository = Repository::load(scratch.path());

    assert_eq!(refused(&repository), [".cargo", "x.txt"]);
    for finding in &repository.walk_findings {
        assert!(finding.what.contains("symbolic link"), "{finding}");
    }
}

#[test]
fn a_name_that_is_not_utf8_is_refused_at_its_place_below_the_root() {
    use std::os::unix::ffi::OsStrExt;
    let scratch = tree(&[("Cargo.toml", ""), ("sub/dir/kept.rs", "//! Kept.\n")]);
    let name = std::ffi::OsStr::from_bytes(b"a\xff.rs");
    fs::write(scratch.join("sub/dir").join(name), "unsafe").expect("a name that is not UTF-8");

    let repository = Repository::load(scratch.path());

    assert_eq!(refused(&repository), ["sub/dir/a\u{fffd}.rs"]);
}

//! The one exception to the workspace's rule against `unsafe`, and the
//! rules for every Rust source and manifest of the repository that come with
//! it (ADR-0011, X3; "Follow-up" 2, test 16).
//!
//! - Item 1: `tools/cli/xfsz/src/lib.rs` and its manifest are the pinned
//!   texts, byte for byte.
//! - Item 2: every source is read as rustc reads it, with no byte-order mark
//!   and no first line that rustc takes as a shebang; with comments and
//!   literals set aside, the keyword `unsafe` and the identifiers
//!   `unsafe_code`, `link_section` and `global_asm` occur only there, the
//!   last once, for the entry point of the statically linked command
//!   (ADR-0017 U1); `asm`, `naked_asm`, `include`, `macro_export`,
//!   `no_mangle` and `export_name` occur nowhere; `path` occurs in no
//!   attribute.
//! - Item 3: every manifest but the exception's takes the workspace's
//!   lints, the exception's table is the workspace's with
//!   `unsafe_code = "deny"`, and the root keeps `forbid`; no build script,
//!   no proc-macro crate, no `[project]` table, no target `path` but a
//!   relative `.rs` file below its manifest, no Cargo configuration in the
//!   repository.
//! - Item 4: no doc comment holds a code block that rustdoc would compile;
//!   `doc` occurs in no attribute; no block doc comment.
//! - `main` of the `vertex` command begins with the call of the exception.
//!
//! The repository's root is two directories above this package's manifest
//! (`CARGO_MANIFEST_DIR`), and must hold the workspace's `Cargo.toml`.
//! Everything below it is read, except the root's `target/` and `.git/`: a
//! nested build directory is read like any other, so one that holds Rust
//! sources or manifests, such as the copies `cargo package` makes, fails
//! these tests and names the file.

mod common;
mod source_rules;

use source_rules::repository::Repository;
use source_rules::{Finding, assert_none, rules};
use std::sync::OnceLock;

/// This repository, read once for every test here.
fn this_repository() -> &'static Repository {
    static READ: OnceLock<Repository> = OnceLock::new();
    READ.get_or_init(Repository::of_this_repository)
}

/// What the walk itself found: symbolic links, and files that could not be
/// read or are not regular files.
#[test]
fn every_file_the_rules_need_can_be_read() {
    assert_none(&this_repository().walk_findings, "the walk");
}

#[test]
fn the_exception_is_the_pinned_text() {
    assert_none(&rules::exception_is_pinned(this_repository()), "item 1");
}

#[test]
fn every_source_is_read_as_rustc_reads_it() {
    assert_none(&rules::read_as_rustc_reads_it(this_repository()), "item 2");
}

#[test]
fn only_the_exception_names_unsafe_or_unsafe_code() {
    assert_none(
        &rules::unsafe_only_in_the_exception(this_repository()),
        "item 2",
    );
}

#[test]
fn no_source_holds_a_name_that_item_2_allows_nowhere() {
    assert_none(&rules::no_listed_identifier(this_repository()), "item 2");
}

#[test]
fn no_attribute_names_path_or_doc() {
    assert_none(
        &rules::no_path_or_doc_attribute(this_repository()),
        "items 2 and 4",
    );
}

#[test]
fn the_manifests_take_the_workspace_lints_and_cargo_reads_nothing_else() {
    assert_none(
        &rules::manifests_and_configuration(this_repository()),
        "item 3",
    );
}

#[test]
fn no_doc_comment_holds_a_block_rustdoc_would_compile() {
    assert_none(&rules::no_compiled_doc_block(this_repository()), "item 4");
}

#[test]
fn main_of_the_command_begins_with_the_call() {
    assert_none(
        &rules::main_begins_with_the_call(this_repository()),
        "the start of main",
    );
}

/// The walk reads this file, and the words it names only in comments and
/// literals are not refused: a check of the test itself.
#[test]
fn this_file_is_read() {
    let read = this_repository()
        .sources
        .contains_key("tools/cli/tests/unsafe_exception.rs");
    assert!(
        read,
        "{:?}",
        Finding::new("tools/cli/tests/unsafe_exception.rs", "not read")
    );
}

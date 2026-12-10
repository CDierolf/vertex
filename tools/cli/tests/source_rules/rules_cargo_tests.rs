//! The reviewer of `6be7420`'s probes, each a repository held in memory that
//! the rules passed although rustc or Cargo compiles or runs what items 1 to
//! 3 refuse (R61-1, R61-2 and R61-4), and the forms beside them. Written by
//! hand before the rules that refuse them.

use super::pinned::PINNED;
use super::repository::Repository;
use super::rules_tests::{MAIN, refusing};

/// The workspace's manifest, its lint tables as the repository's are.
const ROOT: &str = "[workspace]\nresolver = \"3\"\nmembers = [\"compiler\", \"tools/cli\"]\n\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\nmissing_docs = \"warn\"\n\n[workspace.lints.clippy]\ncast_possible_truncation = \"warn\"\ncast_possible_wrap = \"warn\"\ncast_sign_loss = \"warn\"\ndbg_macro = \"warn\"\ntodo = \"warn\"\nunimplemented = \"warn\"\n";

/// `tools/cli/xfsz/Cargo.toml` as it is.
const XFSZ: &str = "[package]\nname = \"vertex-xfsz\"\ndescription = \"One call to the C library, to ignore SIGXFSZ, for the `vertex` command (ADR-0011).\"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\nlicense.workspace = true\npublish.workspace = true\n\n# The workspace's lints, except `unsafe_code`: the workspace forbids it, and\n# this crate denies it so that its one function may allow it (ADR-0011). A\n# table of the crate's own replaces the workspace's entirely, so the\n# workspace's other lints are repeated here; a test compares the two.\n[lints.rust]\nunsafe_code = \"deny\"\nmissing_docs = \"warn\"\n\n[lints.clippy]\ncast_possible_truncation = \"warn\"\ncast_possible_wrap = \"warn\"\ncast_sign_loss = \"warn\"\ndbg_macro = \"warn\"\ntodo = \"warn\"\nunimplemented = \"warn\"\n";

const COMPILER: &str = "[package]\nname = \"vertex-compiler\"\n\n[lib]\npath = \"lib.rs\"\n\n[lints]\nworkspace = true\n";
const COMMAND: &str = "[package]\nname = \"vertex-cli\"\n\n[lib]\nname = \"vertex_cli\"\npath = \"src/lib.rs\"\n\n[[bin]]\nname = \"vertex\"\npath = \"src/main.rs\"\n\n[lints]\nworkspace = true\n";

/// A package's manifest that takes the workspace's lints, with `rest`.
fn package(name: &str, rest: &str) -> String {
    format!("[package]\nname = \"{name}\"\n{rest}\n[lints]\nworkspace = true\n")
}

/// The repository as it is, its manifests whole, with `changes`: each a
/// path and its new text.
fn repository(changes: &[(&str, &str)]) -> Repository {
    let mut files: Vec<(String, String)> = [
        ("Cargo.toml", ROOT),
        ("compiler/Cargo.toml", COMPILER),
        ("compiler/lib.rs", "//! The compiler.\n"),
        ("tools/cli/Cargo.toml", COMMAND),
        ("tools/cli/src/lib.rs", "//! The command's library.\n"),
        ("tools/cli/src/main.rs", MAIN),
        ("tools/cli/xfsz/Cargo.toml", XFSZ),
        ("tools/cli/xfsz/src/lib.rs", PINNED),
    ]
    .iter()
    .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
    .collect();
    for (path, text) in changes {
        files.retain(|(present, _)| present != path);
        files.push(((*path).to_owned(), (*text).to_owned()));
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    Repository::of(&files)
}

/// S1's module: rustc takes its first line as a shebang and compiles the
/// rest, which the test reads as one block comment.
const S1: &str = "#! /*\n/// A probe of the review.\n#[macro_export]\nmacro_rules! probe_s1 {\n    () => {\n        unsafe { core::ptr::read_volatile(&42u8) }\n    };\n}\n// */\n";

#[test]
fn the_repository_as_it_is_passes() {
    assert_eq!(refusing(&repository(&[])), [] as [&str; 0]);
}

#[test]
fn s4b_the_exceptions_manifest_naming_another_file_is_refused() {
    let manifest = format!("{XFSZ}\n[lib]\npath = \"src/lib.txt\"\n");
    let txt = format!("{PINNED}\npub fn more() {{}}\n");
    let probe = repository(&[
        ("tools/cli/xfsz/Cargo.toml", &manifest),
        ("tools/cli/xfsz/src/lib.txt", &txt),
    ]);
    assert_eq!(refusing(&probe), ["item 1", "item 3"]);
    // Any other change to it, a comment included, is refused by item 1.
    let comment = format!("{XFSZ}# x\n");
    let probe = repository(&[("tools/cli/xfsz/Cargo.toml", &comment)]);
    assert_eq!(refusing(&probe), ["item 1"]);
}

#[test]
fn s4_a_target_path_that_is_not_a_relative_rs_file_below_the_manifest_is_refused() {
    for path in [
        "src/lib.txt",
        "src/lib.RS",
        "src/lib",
        "../lib.rs",
        "src/../../lib.rs",
        "/tmp/lib.rs",
        "target/lib.rs",
        "src/.git/lib.rs",
    ] {
        for table in [
            "[lib]",
            "[[bin]]\nname = \"b\"",
            "[[example]]\nname = \"e\"",
            "[[test]]\nname = \"t\"",
            "[[bench]]\nname = \"c\"",
        ] {
            let manifest = package("probetxt", &format!("{table}\npath = \"{path}\"\n"));
            let probe = repository(&[("probetxt/Cargo.toml", &manifest)]);
            assert_eq!(refusing(&probe), ["item 3"], "{table} {path}");
        }
    }
    // A path that is not a string is refused too.
    let manifest = package("probetxt", "[lib]\npath = 1\n");
    let probe = repository(&[("probetxt/Cargo.toml", &manifest)]);
    assert_eq!(refusing(&probe), ["item 3"]);
    // Today's forms pass.
    for path in ["lib.rs", "src/lib.rs", "./src/lib.rs", "src/bin/b.rs"] {
        let manifest = package("probetxt", &format!("[lib]\npath = \"{path}\"\n"));
        let probe = repository(&[("probetxt/Cargo.toml", &manifest)]);
        assert_eq!(refusing(&probe), [] as [&str; 0], "{path}");
    }
}

#[test]
fn s1_a_first_line_rustc_takes_as_a_shebang_is_refused() {
    let probe = repository(&[("compiler/probe_s1.rs", S1)]);
    assert_eq!(refusing(&probe), ["item 2, as rustc reads it"]);
    for first in [
        "#!/bin/sh\n",
        "#!\n",
        "#! /// d\n[allow(dead_code)]\n",
        "#!\u{a0}[allow(dead_code)]\n",
        "#!\u{3000}[allow(dead_code)]\n",
        "#!/* open\n[allow(dead_code)]\n",
    ] {
        let text = format!("{first}//! A module.\n");
        let probe = repository(&[("compiler/m.rs", &text)]);
        assert_eq!(refusing(&probe), ["item 2, as rustc reads it"], "{first:?}");
    }
    // A block doc comment after `#!` makes a shebang too; item 4 refuses
    // the comment as well.
    let probe = repository(&[("compiler/m.rs", "#!/*! d */[allow(dead_code)]\n")]);
    assert_eq!(refusing(&probe), ["item 2, as rustc reads it", "item 4"]);
}

#[test]
fn s1_with_a_byte_order_mark_is_refused_and_so_is_any_byte_order_mark() {
    let text = format!("\u{feff}{S1}");
    let probe = repository(&[("compiler/probe_s1.rs", &text)]);
    assert_eq!(refusing(&probe), ["item 2, as rustc reads it"]);
    let probe = repository(&[("compiler/m.rs", "\u{feff}//! A module.\n")]);
    assert_eq!(refusing(&probe), ["item 2, as rustc reads it"]);
}

#[test]
fn an_inner_attribute_at_the_start_of_a_file_is_read_as_rustc_reads_it() {
    // rustc 1.100.1 reads each of these as `#![...]`, so the test reads it
    // as an attribute, judged by the other rules.
    for first in [
        "#![allow(dead_code)]\n",
        "#!\n[allow(dead_code)]\n",
        "#! // c\n[allow(dead_code)]\n",
        "#!/* c */[allow(dead_code)]\n",
        "#!\u{200e}[allow(dead_code)]\n",
        "#!\r\n[allow(dead_code)]\n",
        "#!/**/[allow(dead_code)]\n",
        "#!/*** c */[allow(dead_code)]\n",
        "#!//// c\n[allow(dead_code)]\n",
    ] {
        let text = format!("{first}//! A module.\n");
        let probe = repository(&[("compiler/m.rs", &text)]);
        assert_eq!(refusing(&probe), [] as [&str; 0], "{first:?}");
    }
    let probe = repository(&[("compiler/m.rs", "#!\n[doc = \"x\"]\n")]);
    assert_eq!(refusing(&probe), ["items 2 and 4, attributes"]);
}

#[test]
fn s3_a_project_table_is_refused() {
    let manifest = "[project]\nname = \"probeproj\"\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n[lints]\nworkspace = true\n";
    let probe = repository(&[
        ("probeproj/Cargo.toml", manifest),
        (
            "probeproj/build.rs",
            "//! A probe of the review.\n\nfn main() {}\n",
        ),
        ("probeproj/src/lib.rs", "//! A probe of the review.\n"),
    ]);
    assert_eq!(refusing(&probe), ["item 3"]);
    let probe = repository(&[(
        "probeproj/Cargo.toml",
        "[project]\nname = \"p\"\n\n[lints]\nworkspace = true\n",
    )]);
    assert_eq!(refusing(&probe), ["item 3"]);
}

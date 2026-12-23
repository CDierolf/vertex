//! Items 1 to 4 and the start of `main`, each run on a small repository
//! held in memory: one that keeps every rule, and changes of it, each of
//! which one rule must refuse. Written by hand before the rules existed.

use super::Finding;
use super::pinned::{PINNED, PINNED_MANIFEST};
use super::repository::Repository;
use super::rules;

pub(super) const ROOT: &str = "[workspace]\nmembers = [\"compiler\", \"tools/cli\"]\n\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\nmissing_docs = \"warn\"\n\n[workspace.lints.clippy]\ncast_possible_truncation = \"warn\"\ncast_possible_wrap = \"warn\"\ncast_sign_loss = \"warn\"\ndbg_macro = \"warn\"\ntodo = \"warn\"\nunimplemented = \"warn\"\n";
const COMPILER: &str = "[package]\nname = \"vertex-compiler\"\n\n[lints]\nworkspace = true\n";
pub(super) const COMMAND: &str = "[package]\nname = \"vertex-cli\"\n\n[[bin]]\nname = \"vertex\"\npath = \"src/main.rs\"\n\n[lints]\nworkspace = true\n";
const LIB: &str = "//! The compiler.\n\n/// A function.\npub fn f() {}\n";
pub(super) const MAIN: &str = "//! The command.\n\nuse std::process::ExitCode;\n\nfn main() -> ExitCode {\n    vertex_xfsz::ignore_file_size_signal();\n    ExitCode::SUCCESS\n}\n";

type Rule = fn(&Repository) -> Vec<Finding>;

/// Every rule, by name.
const RULES: [(&str, Rule); 8] = [
    ("item 1", rules::exception_is_pinned),
    ("item 2, as rustc reads it", rules::read_as_rustc_reads_it),
    ("item 2, unsafe", rules::unsafe_only_in_the_exception),
    ("item 2, identifiers", rules::no_listed_identifier),
    ("items 2 and 4, attributes", rules::no_path_or_doc_attribute),
    ("item 3", rules::manifests_and_configuration),
    ("item 4", rules::no_compiled_doc_block),
    ("main", rules::main_begins_with_the_call),
];

/// The repository that keeps every rule, with `changes` made to it: each
/// a path and its new text, or `None` to take the file away.
pub(super) fn repository(changes: &[(&str, Option<&str>)]) -> Repository {
    let mut files = vec![
        ("Cargo.toml", ROOT.to_owned()),
        ("compiler/Cargo.toml", COMPILER.to_owned()),
        ("compiler/lib.rs", LIB.to_owned()),
        ("tools/cli/Cargo.toml", COMMAND.to_owned()),
        ("tools/cli/src/main.rs", MAIN.to_owned()),
        ("tools/cli/xfsz/Cargo.toml", PINNED_MANIFEST.to_owned()),
        ("tools/cli/xfsz/src/lib.rs", PINNED.to_owned()),
    ];
    for (name, text) in changes {
        files.retain(|(present, _)| present != name);
        if let Some(text) = text {
            files.push((name, (*text).to_owned()));
        }
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (*name, text.as_str()))
        .collect();
    Repository::of(&files)
}

/// The names of the rules that find something in `repository`.
pub(super) fn refusing(repository: &Repository) -> Vec<&'static str> {
    RULES
        .iter()
        .filter(|(_, rule)| !rule(repository).is_empty())
        .map(|(name, _)| *name)
        .collect()
}

/// `compiler/lib.rs` with `code` added at its end.
pub(super) fn in_lib(code: &str) -> String {
    format!("{LIB}{code}\n")
}

#[test]
fn the_repository_as_it_should_be_keeps_every_rule() {
    let repository = repository(&[]);
    for (name, rule) in RULES {
        assert_eq!(rule(&repository), [], "{name}");
    }
}

#[test]
fn words_in_comments_and_literals_are_not_refused() {
    let lib = in_lib(concat!(
        "// asm include unsafe unsafe_code global_asm naked_asm macro_export\n",
        "/* #[path = \"x\"] #[doc(hidden)] */\n",
        "/// The words asm, include and unsafe, in a doc comment.\n",
        "pub const WORDS: &str = \"asm include unsafe #[doc] #[path]\";\n",
        "pub const RAW: &str = r#\"unsafe { asm!(\"\") }\"#;\n",
        "#[cfg_attr(feature = \"doc\", allow(dead_code))]\n",
        "#[expect(dead_code, reason = \"see the doc, and the path\")]\n",
        "fn g() { let path = 1; let doc = path; let _ = doc; }",
    ));
    assert_eq!(
        refusing(&repository(&[("compiler/lib.rs", Some(&lib))])),
        [""; 0]
    );
}

#[test]
fn unsafe_and_unsafe_code_outside_the_exception_are_refused() {
    for code in [
        "pub fn g() -> u8 { let x = 1; unsafe { *std::ptr::addr_of!(x) } }",
        "#[allow(unsafe_code)]\npub fn g() {}",
        "#![allow(unsafe_code)]",
        "#[cfg_attr(all(), allow(unsafe_code))]\npub fn g() {}",
        "#[allow(r#unsafe_code)]\npub fn g() {}",
        // A redundant `forbid` is refused too (C3).
        "#![forbid(unsafe_code)]",
    ] {
        assert_eq!(
            refusing(&repository(&[("compiler/lib.rs", Some(&in_lib(code)))])),
            ["item 2, unsafe"],
            "{code}"
        );
    }
    // `no_mangle` is listed too (ADR-0012 W4's amendment of X3).
    let mangle = in_lib("#[unsafe(no_mangle)]\npub extern \"C\" fn g() {}");
    assert_eq!(
        refusing(&repository(&[("compiler/lib.rs", Some(&mangle))])),
        ["item 2, unsafe", "item 2, identifiers"]
    );
    let test = "//! A test.\n#![forbid(unsafe_code)]\n";
    assert_eq!(
        refusing(&repository(&[("tools/cli/tests/x.rs", Some(test))])),
        ["item 2, unsafe"]
    );
    // A crate beside the exception at `deny`: its own tests (R1).
    let beside = "#[allow(unsafe_code)]\n#[test]\nfn t() { unsafe {} }\n";
    assert_eq!(
        refusing(&repository(&[("tools/cli/xfsz/tests/x.rs", Some(beside))])),
        ["item 2, unsafe"]
    );
}

#[test]
fn the_listed_identifiers_are_refused_in_any_position() {
    for code in [
        "use std::include as probe_inc;",
        "r#include!(\"x.txt\");",
        "#[macro_export]\nmacro_rules! m { () => {} }",
        "fn asm() {}",
        "mod include {}",
        "macro_rules! m { ($x:ident) => { $x!(\"probe.txt\"); } }\nm!(include);",
        "pub fn g() { std::arch::naked_asm!(\"\") }",
    ] {
        assert_eq!(
            refusing(&repository(&[("compiler/lib.rs", Some(&in_lib(code)))])),
            ["item 2, identifiers"],
            "{code}"
        );
    }
    // `global_asm` is counted, since the exception holds it once (ADR-0017
    // U1): anywhere else it is refused by the count.
    for code in [
        "core::arch::global_asm!(\"\");",
        "pub use core::arch::global_asm as probe_ga;",
    ] {
        assert_eq!(
            refusing(&repository(&[("compiler/lib.rs", Some(&in_lib(code)))])),
            ["item 2, unsafe"],
            "{code}"
        );
    }
}

#[test]
fn path_and_doc_in_an_attribute_are_refused() {
    for code in [
        "#[path = \"probe.txt\"]\nmod probe;",
        "#[cfg_attr(all(), path = \"probe.txt\")]\nmod probe;",
        "#[doc(hidden)]\npub fn g() {}",
        "#[doc = \"x\"]\npub fn g() {}",
        "#![doc = \"x\"]",
        "# [ doc = \"x\" ]\npub fn g() {}",
        "#[cfg_attr(all(), doc = \"```\\nlet x = 1;\\n```\")]\npub fn g() {}",
        "#[cfg(doc)]\npub fn g() {}",
        // A macro's metavariable may stand for `path` or `doc` once the
        // macro is expanded, so an attribute that holds one is refused.
        "macro_rules! m {\n    ($a:ident) => {\n        #[$a = \"probe.txt\"]\n        mod probe;\n    };\n}\nm!(path);",
        "macro_rules! d {\n    ($a:ident) => {\n        #[$a = \"x\"]\n        pub fn w() {}\n    };\n}\nd!(doc);",
        "macro_rules! f {\n    ($(#[$m:meta])* $i:item) => {\n        $(#[$m])* $i\n    };\n}",
    ] {
        assert_eq!(
            refusing(&repository(&[("compiler/lib.rs", Some(&in_lib(code)))])),
            ["items 2 and 4, attributes"],
            "{code}"
        );
    }
}

#[test]
fn the_exception_must_be_the_pinned_text_byte_for_byte() {
    let changed = PINNED.replace("= 25;", "= 24;");
    let longer = format!("{PINNED}\n");
    for text in [changed.as_str(), longer.as_str(), ""] {
        assert!(
            refusing(&repository(&[("tools/cli/xfsz/src/lib.rs", Some(text))])).contains(&"item 1")
        );
    }
    assert!(refusing(&repository(&[("tools/cli/xfsz/src/lib.rs", None)])).contains(&"item 1"));
}

#[test]
fn the_manifests_and_the_files_cargo_reads_are_checked() {
    let with_rust_table = COMPILER.replace(
        "[lints]\nworkspace = true\n",
        "[lints.rust]\nunsafe_code = \"allow\"\n",
    );
    let changes: [(&str, Option<&str>); 4] = [
        ("compiler/Cargo.toml", Some(&with_rust_table)),
        (
            ".cargo/config.toml",
            Some("[build]\nrustflags = [\"--cap-lints=allow\"]\n"),
        ),
        ("tools/cli/.cargo/config", Some("[build]\n")),
        ("Cargo.toml", Some(&ROOT.replace("forbid", "deny"))),
    ];
    for change in changes {
        assert_eq!(refusing(&repository(&[change])), ["item 3"], "{change:?}");
    }
    // Since the reviewer of `6be7420`'s R61-1 the exception's manifest is
    // pinned too, so item 1 refuses it as well.
    let changes: [(&str, Option<&str>); 2] = [
        ("tools/cli/xfsz/Cargo.toml", Some(COMPILER)),
        ("tools/cli/xfsz/Cargo.toml", None),
    ];
    for change in changes {
        assert_eq!(
            refusing(&repository(&[change])),
            ["item 1", "item 3"],
            "{change:?}"
        );
    }
    // A build script is a Rust source too, so its words are read as well;
    // this one has none.
    assert_eq!(
        refusing(&repository(&[(
            "compiler/build.rs",
            Some("fn main() {}\n")
        )])),
        ["item 3"]
    );
}

#[test]
fn a_block_doc_comment_or_a_doc_block_rustdoc_compiles_is_refused() {
    for code in [
        "/** A block doc comment. */\npub fn g() {}",
        "/*! An inner one. */",
        "/// A probe.\n///\n/// ~~~\n/// let x = 1;\n/// ~~~\npub fn g() {}",
        "/// A probe:\n///\n///     let x = 1;\npub fn g() {}",
        "///text\n///\n///    let x = 1;\npub fn g() {}",
    ] {
        assert_eq!(
            refusing(&repository(&[("compiler/lib.rs", Some(&in_lib(code)))])),
            ["item 4"],
            "{code}"
        );
    }
}

#[test]
fn main_must_begin_with_the_call() {
    let call = "    vertex_xfsz::ignore_file_size_signal();\n";
    let before = MAIN.replace(
        call,
        &format!("    let early = 1;\n{call}    let _ = early;\n"),
    );
    let without = MAIN.replace(call, "");
    let commented = MAIN.replace(call, &format!("    // {}", call.trim_start()));
    let in_a_block = MAIN.replace(call, &format!("    {{\n    {call}    }}\n"));
    let item_first = MAIN.replace(call, &format!("    use std::fs;\n{call}"));
    let twice = format!("{MAIN}\n#[cfg(any())]\nfn main() {{}}\n");
    for text in [
        &before,
        &without,
        &commented,
        &in_a_block,
        &item_first,
        &twice,
    ] {
        assert_eq!(
            refusing(&repository(&[("tools/cli/src/main.rs", Some(text))])),
            ["main"],
            "{text}"
        );
    }
    // The call must be the exception's: no other `vertex_xfsz` or
    // `ignore_file_size_signal` for its path to reach, and no other `main`.
    let decoy =
        format!("{MAIN}\nmod vertex_xfsz {{\n    pub fn ignore_file_size_signal() {{}}\n}}\n");
    let made_by_a_macro = format!(
        "{}\nmacro_rules! m {{\n    ($n:ident) => {{\n        fn $n() {{}}\n    }};\n}}\nm!(main);\n",
        MAIN.replace("fn main", "#[cfg(any())]\nfn main")
    );
    for text in [&decoy, &made_by_a_macro] {
        assert_eq!(
            refusing(&repository(&[("tools/cli/src/main.rs", Some(text))])),
            ["main"],
            "{text}"
        );
    }
    let glob = MAIN.replace(
        "use std::process::ExitCode;",
        "use std::process::ExitCode;\nuse vertex_compiler::*;",
    );
    let elsewhere_decoy =
        in_lib("pub mod vertex_xfsz {\n    pub fn ignore_file_size_signal() {}\n}");
    let changes = [
        ("tools/cli/src/main.rs", Some(glob.as_str())),
        ("compiler/lib.rs", Some(elsewhere_decoy.as_str())),
    ];
    assert_eq!(refusing(&repository(&changes)), ["main"]);
    let comment_first = MAIN.replace(call, &format!("    // First, before any thread.\n{call}"));
    assert_eq!(
        refusing(&repository(&[(
            "tools/cli/src/main.rs",
            Some(&comment_first)
        )])),
        [""; 0]
    );
    let elsewhere = COMMAND.replace("src/main.rs", "src/other.rs");
    assert_eq!(
        refusing(&repository(&[("tools/cli/Cargo.toml", Some(&elsewhere))])),
        ["main"]
    );
    assert_eq!(
        refusing(&repository(&[("tools/cli/src/main.rs", None)])),
        ["main"]
    );
}

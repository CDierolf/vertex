//! The reviewer of `6be7420`'s probes, each a repository held in memory that
//! the rules passed although rustc or Cargo compiles or runs what items 1 to
//! 3 refuse (R61-1, R61-2 and R61-4), and the forms beside them. Written by
//! hand before the rules that refuse them.

use super::pinned::{PINNED, PINNED_MANIFEST as XFSZ};
use super::repository::Repository;
use super::rules_tests::{MAIN, ROOT, refusing};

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

/// The command's manifest with `more` after its tables.
fn command_with(more: &str) -> String {
    format!(
        "{COMMAND}\n[dependencies]\nvertex-compiler = {{ path = \"../../compiler\" }}\nvertex-xfsz = {{ path = \"xfsz\" }}\n{more}"
    )
}

#[test]
fn a_package_a_manifest_names_must_be_one_the_test_reads() {
    // Found by the implementing step's survey of round four (m21 to m23 and
    // m38): a dependency or a member under the root's `target/`, which the
    // test does not read, passed while Cargo 1.100.1 compiled its `unsafe`
    // block under its own lint table. The same for one outside the
    // repository (m16 to m19). Each manifest named here is absent from the
    // repository, as one under `target/`, `.git/` or outside is to the walk.
    let probe = [("target/probe/src/lib.rs", "//! A probe.\n")];
    for more in [
        "probe = { path = \"../../target/probe\" }\n",
        "probe = { path = \"/tmp/probe\" }\n",
        "probe = { path = \"../../../probe\" }\n",
        "probe = { path = 1 }\n",
        "[dev-dependencies]\nprobe = { path = \"../../target/probe\" }\n",
        "[build-dependencies]\nprobe = { path = \"../../target/probe\" }\n",
        "[target.'cfg(unix)'.dependencies]\nprobe = { path = \"../../target/probe\" }\n",
        "[target.'cfg(unix)'.dev-dependencies]\nprobe = { path = \"/tmp/probe\" }\n",
    ] {
        let manifest = command_with(more);
        let mut changes = vec![("tools/cli/Cargo.toml", manifest.as_str())];
        changes.extend(probe);
        assert_eq!(refusing(&repository(&changes)), ["item 3"], "{more}");
    }
    for root in [
        ROOT.replace(
            "members = [\"compiler\", \"tools/cli\"]",
            "members = [\"compiler\", \"tools/cli\", \"target/probe\"]",
        ),
        ROOT.replace(
            "members = [\"compiler\", \"tools/cli\"]",
            "members = [\"compiler\", \"tools/cli\", \"*/probe\"]",
        ),
        ROOT.replace(
            "members = [\"compiler\", \"tools/cli\"]",
            "members = [\"compiler\", \"tools/cli\"]\ndefault-members = [\"../probe\"]",
        ),
        format!("{ROOT}\n[workspace.dependencies]\nprobe = {{ path = \"target/probe\" }}\n"),
        format!("{ROOT}\n[patch.crates-io]\nprobe = {{ path = \"/tmp/probe\" }}\n"),
        format!("{ROOT}\n[replace]\n\"probe:0.1.0\" = {{ path = \"../probe\" }}\n"),
    ] {
        let mut changes = vec![("Cargo.toml", root.as_str())];
        changes.extend(probe);
        assert_eq!(refusing(&repository(&changes)), ["item 3"], "{root}");
    }
    let elsewhere = COMPILER.replace("[lib]", "workspace = \"/tmp/ws\"\n\n[lib]");
    assert_eq!(
        refusing(&repository(&[("compiler/Cargo.toml", &elsewhere)])),
        ["item 3"]
    );
    // Paths that lead to a manifest the test reads pass, written as today's
    // or otherwise.
    for more in [
        "",
        "[dev-dependencies]\nvertex-compiler-again = { path = \"../../compiler/\", package = \"vertex-compiler\" }\n",
        "[build-dependencies]\nprobe = { path = \"./../.././compiler\" }\n",
    ] {
        let manifest = command_with(more);
        let probe = repository(&[("tools/cli/Cargo.toml", &manifest)]);
        assert_eq!(refusing(&probe), [] as [&str; 0], "{more}");
    }
    let home = COMPILER.replace("[lib]", "workspace = \"..\"\n\n[lib]");
    assert_eq!(
        refusing(&repository(&[("compiler/Cargo.toml", &home)])),
        [] as [&str; 0]
    );
    // Not closed: a dependency on a registry or a git repository names no
    // path, and passes. `Cargo.lock` under `--locked` and review stop it.
    for more in [
        "libc = \"0.2\"\n",
        "probe = { git = \"https://example.invalid/probe\" }\n",
    ] {
        let manifest = command_with(more);
        let probe = repository(&[("tools/cli/Cargo.toml", &manifest)]);
        assert_eq!(refusing(&probe), [] as [&str; 0], "{more}");
    }
}

/// The root's manifest with a package of its own whose library is `path`.
fn root_with_package(path: &str) -> String {
    format!(
        "{ROOT}\n[package]\nname = \"probe-root\"\n\n[lib]\npath = \"{path}\"\n\n[lints]\nworkspace = true\n"
    )
}

#[test]
fn r61_7_a_rust_source_directly_in_the_root_is_refused() {
    // The reviewer of `a156f5c`'s ROOTPKG: a crate root in the repository's
    // root declares `mod target;`, which rustc 1.100.1 reads from the root's
    // `target/`, where the walk does not look. Its `target/mod.rs` is absent
    // here, as it is to the walk. The test passed it.
    let root = root_with_package("lib.rs");
    let command = command_with("probe-root = { path = \"../..\" }\n");
    for lib in [
        "//! A probe of the review.\n\nmod target;\n",
        "//! A probe.\n\nmod target {\n    mod x;\n}\n",
    ] {
        let probe = repository(&[
            ("Cargo.toml", root.as_str()),
            ("lib.rs", lib),
            ("tools/cli/Cargo.toml", command.as_str()),
        ]);
        assert_eq!(refusing(&probe), ["item 3"], "{lib}");
    }
    // Any Rust source there is refused, a crate root or not.
    let probe = repository(&[("notes.rs", "//! A probe.\n")]);
    assert_eq!(refusing(&probe), ["item 3"]);
    // The root's manifest may not name a file directly in the root as a
    // target, in any spelling, even when the file is absent.
    for path in ["lib.rs", "./lib.rs", "././main.rs"] {
        let root = root_with_package(path);
        let probe = repository(&[("Cargo.toml", root.as_str())]);
        assert_eq!(refusing(&probe), ["item 3"], "{path}");
    }
    // One level down, as every package of the repository has it, passes.
    let root = root_with_package("src/lib.rs");
    let probe = repository(&[
        ("Cargo.toml", root.as_str()),
        ("src/lib.rs", "//! A probe.\n"),
    ]);
    assert_eq!(refusing(&probe), [] as [&str; 0]);
}

#[test]
fn r61_8_a_toolchain_file_anywhere_is_refused() {
    // The reviewer of `a156f5c`'s TOOLCHAIN: rustup reads `rust-toolchain`
    // or `rust-toolchain.toml` from the directory it is run in and those
    // above it, before the toolchain the checks are run with.
    for (path, text) in [
        (
            "rust-toolchain.toml",
            "[toolchain]\nchannel = \"nightly\"\n",
        ),
        ("rust-toolchain", "nightly\n"),
        (
            "compiler/rust-toolchain.toml",
            "[toolchain]\nchannel = \"nightly\"\n",
        ),
        ("tools/cli/rust-toolchain", "nightly\n"),
    ] {
        let probe = repository(&[(path, text)]);
        assert_eq!(refusing(&probe), ["item 3"], "{path}");
    }
    // A Cargo configuration is refused whatever it holds, `[env]`, which
    // can set `RUSTC_BOOTSTRAP` for rustc, and `[unstable]` included.
    for text in [
        "[env]\nRUSTC_BOOTSTRAP = \"1\"\n",
        "[unstable]\nbuild-std = [\"core\"]\n",
    ] {
        let probe = repository(&[(".cargo/config.toml", text)]);
        assert_eq!(refusing(&probe), ["item 3"], "{text}");
    }
}

// The cases below were added after the mutation check of `a156f5c`.

#[test]
fn a_dependency_table_spelled_with_an_underscore_is_read() {
    for kind in ["dev_dependencies", "build_dependencies"] {
        let manifest = command_with(&format!("\n[{kind}]\nx = {{ path = \"../missing\" }}\n"));
        let probe = repository(&[("tools/cli/Cargo.toml", manifest.as_str())]);
        assert_eq!(refusing(&probe), ["item 3"], "{kind}");
    }
}

#[test]
fn members_that_are_not_an_array_are_read_as_one_path() {
    // Cargo 1.100.1 refuses `members` that is not an array ("invalid type:
    // string, expected a sequence"; `try-025c/gate3b/r5-members/`). Item 3
    // takes such a value as one named path and holds it to the rule for
    // one: a text leading to a manifest the test reads passes item 3, and
    // anything else is refused.
    let with = |members: &str| {
        ROOT.replace(
            "members = [\"compiler\", \"tools/cli\"]",
            &format!("members = {members}"),
        )
    };
    for members in ["\"../x\"", "3", "\"target/probe\""] {
        let root = with(members);
        let probe = repository(&[("Cargo.toml", root.as_str())]);
        assert_eq!(refusing(&probe), ["item 3"], "{members}");
    }
    let root = with("\"compiler\"");
    let probe = repository(&[("Cargo.toml", root.as_str())]);
    assert_eq!(refusing(&probe), [] as [&str; 0]);
}

// The cases below were added after the mutation check of `786abad`, each
// with the mutation agent's smallest input.

#[test]
fn a_name_that_only_begins_like_a_toolchain_file_passes() {
    let probe = repository(&[("rust-toolchain.txt", "nightly\n")]);
    assert_eq!(refusing(&probe), [] as [&str; 0]);
}

#[test]
fn a_name_that_only_ends_like_a_toolchain_file_passes() {
    let probe = repository(&[("old-rust-toolchain", "nightly\n")]);
    assert_eq!(refusing(&probe), [] as [&str; 0]);
}

#[test]
fn a_toolchain_files_finding_names_its_path() {
    let probe = repository(&[("a/rust-toolchain", "nightly\n")]);
    let places: Vec<String> = super::rules::manifests_and_configuration(&probe)
        .into_iter()
        .map(|finding| finding.place)
        .collect();
    assert_eq!(places, ["a/rust-toolchain"]);
}

#[test]
fn a_file_in_the_root_whose_name_ends_in_rs_without_the_dot_passes() {
    let probe = repository(&[("bars", "text\n")]);
    assert_eq!(refusing(&probe), [] as [&str; 0]);
}

#[test]
fn a_hidden_rust_source_in_the_root_is_refused() {
    let probe = repository(&[(".hidden.rs", "//! A probe.\n")]);
    assert_eq!(refusing(&probe), ["item 3"]);
}

#[test]
fn a_rust_source_in_the_root_with_a_second_dot_is_refused() {
    let probe = repository(&[("a.b.rs", "//! A probe.\n")]);
    assert_eq!(refusing(&probe), ["item 3"]);
}

#[test]
fn an_empty_part_of_the_roots_target_path_is_no_directory() {
    // Cargo reads `.//lib.rs` as `lib.rs`, in the root.
    let root = root_with_package(".//lib.rs");
    let probe = repository(&[("Cargo.toml", root.as_str())]);
    assert_eq!(refusing(&probe), ["item 3"]);
}

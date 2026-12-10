//! More cases of items 1 to 3 and the start of `main`, each added after the
//! mutation check of pull request #61 because a mutation of the rules
//! passed every case before it. Each case names the input that kills it.

use super::Finding;
use super::pinned::PINNED;
use super::repository::Repository;
use super::rules;
use super::rules_tests::{COMMAND, MAIN, ROOT, in_lib, refusing, repository};

/// The places of `findings`, in order.
fn places(findings: &[Finding]) -> Vec<&str> {
    findings
        .iter()
        .map(|finding| finding.place.as_str())
        .collect()
}

#[test]
fn the_exception_may_hold_unsafe_and_unsafe_code_only_as_often_as_the_pin() {
    let third_unsafe = format!("{PINNED}\nfn g() {{\n    unsafe {{}}\n}}\n");
    let second_lint = format!("{PINNED}\n#[allow(unsafe_code)]\nfn g() {{}}\n");
    for text in [&third_unsafe, &second_lint] {
        let repository = repository(&[("tools/cli/xfsz/src/lib.rs", Some(text))]);
        assert!(
            !rules::unsafe_only_in_the_exception(&repository).is_empty(),
            "{text}"
        );
    }
}

#[test]
fn every_occurrence_is_reported_at_its_own_line() {
    let lib = "//! The compiler.\n\nfn f() {\n    unsafe {}\n}\n\nfn g() {\n    unsafe {}\n}\nfn asm() {}\nmod include {}\n";
    let repository = repository(&[("compiler/lib.rs", Some(lib))]);

    assert_eq!(
        places(&rules::unsafe_only_in_the_exception(&repository)),
        ["compiler/lib.rs:4", "compiler/lib.rs:8"]
    );
    assert_eq!(
        places(&rules::no_listed_identifier(&repository)),
        ["compiler/lib.rs:10", "compiler/lib.rs:11"]
    );
}

#[test]
fn a_lifetime_or_a_label_of_a_listed_name_is_not_the_identifier() {
    let code = "pub fn f<'asm, 'include>(x: &'asm u8) -> &'asm u8 {\n    'include: loop {\n        break 'include;\n    }\n    x\n}";
    assert_eq!(
        refusing(&repository(&[("compiler/lib.rs", Some(&in_lib(code)))])),
        [""; 0]
    );
}

#[test]
fn an_attribute_runs_to_its_own_closing_bracket() {
    for code in [
        // A bracket inside the attribute does not end it.
        "#[cfg_attr(all(), allow([0], doc))]\npub fn g() {}",
        "#[a([[0]], path = \"x.txt\")]\nmod x;",
        // An attribute that does not end runs to the end of the file.
        "#[cfg_attr(all(), doc",
        // An attribute inside another.
        "#[a(#[b] c, doc)]\npub fn g() {}",
        // An inner attribute, spaced out.
        "# ! [ doc = \"x\" ]",
    ] {
        assert_eq!(
            refusing(&repository(&[("compiler/lib.rs", Some(&in_lib(code)))])),
            ["items 2 and 4, attributes"],
            "{code}"
        );
    }
}

#[test]
fn a_hash_that_opens_no_bracket_is_no_attribute() {
    for code in [
        "macro_rules! m {\n    (# doc) => {};\n}\nm!(# doc);",
        "macro_rules! m {\n    (# path [x]) => {};\n}",
        "pub fn g() -> [u8; 1] {\n    [0]\n}\n#[inline]\npub fn path() {}",
    ] {
        assert_eq!(
            refusing(&repository(&[("compiler/lib.rs", Some(&in_lib(code)))])),
            [""; 0],
            "{code}"
        );
    }
}

#[test]
fn a_manifest_that_is_not_toml_or_a_missing_root_is_refused() {
    let unreadable = repository(&[("compiler/Cargo.toml", Some("[package\n"))]);
    let findings = rules::manifests_and_configuration(&unreadable);
    assert_eq!(places(&findings), ["compiler/Cargo.toml"]);
    assert!(
        findings[0].what.contains("not read as TOML"),
        "{findings:?}"
    );

    let rootless = repository(&[("Cargo.toml", None)]);
    assert!(
        places(&rules::manifests_and_configuration(&rootless)).contains(&"Cargo.toml"),
        "the root's manifest is required"
    );
}

#[test]
fn a_build_script_is_refused_beside_every_package_and_only_there() {
    let root_package = format!("{ROOT}\n[package]\nname = \"root\"\n\n[lints]\nworkspace = true\n");
    let package_at_the_root = repository(&[
        ("Cargo.toml", Some(&root_package)),
        ("build.rs", Some("fn main() {}\n")),
    ]);
    assert_eq!(
        build_scripts(&rules::manifests_and_configuration(&package_at_the_root)),
        ["build.rs"]
    );
    // Beside a manifest that declares no package, `build.rs` is no build
    // script: Cargo builds no package there. It is still a Rust source
    // directly in the root, which another of item 3's rules refuses (the
    // reviewer of `a156f5c`'s R61-7).
    let virtual_root = repository(&[("build.rs", Some("fn main() {}\n"))]);
    let findings = rules::manifests_and_configuration(&virtual_root);
    assert_eq!(build_scripts(&findings), [""; 0]);
    assert_eq!(places(&findings), ["build.rs"]);
    assert!(
        findings[0]
            .what
            .contains("directly in the repository's root"),
        "{findings:?}"
    );
}

/// The places of the findings that name a build script.
fn build_scripts(findings: &[Finding]) -> Vec<&str> {
    findings
        .iter()
        .filter(|finding| finding.what.contains("build script"))
        .map(|finding| finding.place.as_str())
        .collect()
}

#[test]
fn cargo_configuration_is_refused_at_every_depth_and_only_by_its_name() {
    for path in [
        ".cargo/config",
        ".cargo/config.toml",
        "tools/.cargo/config",
        "tools/.cargo/config.toml",
        "tools/cli/xfsz/.cargo/config.toml",
    ] {
        let repository = repository(&[(path, Some("[build]\n"))]);
        assert_eq!(
            places(&rules::manifests_and_configuration(&repository)),
            [path]
        );
    }
    for path in [
        "x.cargo/config",
        "tools/x.cargo/config.toml",
        ".cargo/config.txt",
        "cargo/config.toml",
    ] {
        let repository = repository(&[(path, Some("[build]\n"))]);
        assert_eq!(
            rules::manifests_and_configuration(&repository),
            [] as [Finding; 0],
            "{path}"
        );
    }
}

#[test]
fn the_command_has_exactly_one_binary_named_vertex_at_its_main() {
    let renamed = COMMAND.replace("name = \"vertex\"", "name = \"other\"");
    let twice = format!("{COMMAND}\n[[bin]]\nname = \"vertex\"\npath = \"src/main.rs\"\n");
    let none = COMMAND.replace("[[bin]]\nname = \"vertex\"\npath = \"src/main.rs\"\n", "");
    for manifest in [
        renamed.as_str(),
        twice.as_str(),
        none.as_str(),
        "[package\n",
    ] {
        let repository = repository(&[("tools/cli/Cargo.toml", Some(manifest))]);
        assert!(
            places(&rules::main_begins_with_the_call(&repository))
                .contains(&"tools/cli/Cargo.toml"),
            "{manifest}"
        );
    }
    let missing = repository(&[("tools/cli/Cargo.toml", None)]);
    assert!(places(&rules::main_begins_with_the_call(&missing)).contains(&"tools/cli/Cargo.toml"));
}

#[test]
fn the_names_of_the_call_occur_nowhere_else() {
    for code in [
        "pub fn g() { vertex_xfsz::f(); }",
        "pub fn ignore_file_size_signal() {}",
    ] {
        let repository = repository(&[("compiler/lib.rs", Some(&in_lib(code)))]);
        assert_eq!(
            places(&rules::main_begins_with_the_call(&repository)),
            ["compiler/lib.rs:5"],
            "{code}"
        );
    }
    let alias = MAIN.replace(
        "use std::process::ExitCode;",
        "use std::process::ExitCode;\nuse std::process as vertex_xfsz;",
    );
    assert_eq!(
        refusing(&repository(&[("tools/cli/src/main.rs", Some(&alias))])),
        ["main"]
    );
}

#[test]
fn main_is_found_as_the_function_named_main() {
    let helper_first = MAIN.replace("fn main", "fn helper() {}\n\nfn main");
    assert_eq!(
        refusing(&repository(&[(
            "tools/cli/src/main.rs",
            Some(&helper_first)
        )])),
        [""; 0]
    );
    // `main` once, but not as a function.
    let no_function = "//! The command.\n\nconst main: () = ();\n\nfn start() {\n    vertex_xfsz::ignore_file_size_signal();\n}\n";
    let findings = rules::main_begins_with_the_call(&repository(&[(
        "tools/cli/src/main.rs",
        Some(no_function),
    )]));
    assert!(
        findings
            .iter()
            .any(|finding| finding.what.contains("no `fn main`")),
        "{findings:?}"
    );
}

#[test]
fn the_repository_rules_need_a_root_manifest_with_a_workspace() {
    assert!(Repository::is_workspace_root("[workspace]\nmembers = []\n"));
    assert!(Repository::is_workspace_root(
        "[package]\n\n  [workspace]  \n"
    ));
    assert!(!Repository::is_workspace_root("[package]\nname = \"x\"\n"));
    assert!(!Repository::is_workspace_root("[workspace.lints.rust]\n"));
    assert!(!Repository::is_workspace_root(""));
}

// The cases below were added after the mutation check of `a156f5c`.

#[test]
fn a_byte_order_mark_past_the_start_is_no_finding() {
    for code in [
        "// \u{feff}",
        "/// A mark.\npub const MARK: &str = \"\u{feff}\";",
    ] {
        let probe = repository(&[("compiler/lib.rs", Some(&in_lib(code)))]);
        assert_eq!(refusing(&probe), [""; 0], "{code:?}");
    }
}

#[test]
fn a_first_lines_finding_is_at_line_1() {
    for text in ["\u{feff}//! The compiler.\n", "#! /*\n//! The compiler.\n"] {
        let probe = repository(&[("compiler/lib.rs", Some(text))]);
        assert_eq!(
            places(&rules::read_as_rustc_reads_it(&probe)),
            ["compiler/lib.rs:1"],
            "{text:?}"
        );
    }
}

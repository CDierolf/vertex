//! The refusals of item 2 that ADR-0012 W4 adds when it amends X3: the
//! exception holds the keyword `unsafe` nine times and the identifier
//! `link_section` once, no other source holds either, and `no_mangle` and
//! `export_name` occur nowhere. Each case runs on the small repository of
//! `rules_tests`, one refusal to a test. Each was written before the rules
//! changed and seen to fail against them (VTX-026's handoff). Where the
//! rules already refused a case for another reason, the case asks for the
//! new rule's own finding. ADR-0017 U1 adds the entry to the exception, and
//! with it eight lines above what is counted here and one `global_asm`, whose
//! own cases are in `rules_entry_tests`.

use super::Finding;
use super::lexer::{Kind, lex};
use super::pinned::{EXCEPTION, PINNED};
use super::rules;
use super::rules_tests::{MAIN, in_lib, refusing, repository};

/// The lines on which the pinned exception holds the identifier `name`,
/// comments and literals set aside, as the rules read it.
fn lines_in_the_pin(name: &str) -> Vec<usize> {
    lex(PINNED)
        .iter()
        .filter(|token| matches!(token.kind, Kind::Ident { .. }) && token.text == name)
        .map(|token| token.line)
        .collect()
}

/// Each finding as it is printed: `place: what`.
pub(super) fn printed(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(ToString::to_string).collect()
}

/// What each finding says, without its place.
fn said(findings: &[Finding]) -> Vec<&str> {
    findings
        .iter()
        .map(|finding| finding.what.as_str())
        .collect()
}

/// The number of the line that follows `text` and one empty line.
pub(super) fn after(text: &str) -> usize {
    text.lines().count() + 2
}

/// The names of the rules that refuse `compiler/lib.rs` with `code` added.
pub(super) fn refusing_in_lib(code: &str) -> Vec<&'static str> {
    refusing(&repository(&[("compiler/lib.rs", Some(&in_lib(code)))]))
}

/// What item 2's rule on `unsafe` finds in the repository with `path`
/// holding `text`, as printed.
pub(super) fn counted(path: &str, text: &str) -> Vec<String> {
    printed(&rules::unsafe_only_in_the_exception(&repository(&[(
        path,
        Some(text),
    )])))
}

/// An entry in `section`, the function `name`, as W4's start makes one.
fn entry(section: &str, name: &str) -> String {
    format!(
        "#[used]\n#[unsafe(link_section = \"{section}\")]\nstatic ENTRY: extern \"C\" fn() = {name};\n\nextern \"C\" fn {name}() {{}}\n"
    )
}

#[test]
fn the_pinned_exception_holds_what_the_amended_x3_counts() {
    // ADR-0012 W4, "The counts, as the test counts them", and the entry's
    // `global_asm`, on the lines RFC-0006 gives ("How the test of the sources
    // changes").
    assert_eq!(
        lines_in_the_pin("unsafe"),
        [256, 276, 294, 310, 331, 398, 411, 439, 447]
    );
    assert_eq!(lines_in_the_pin("unsafe_code"), [211]);
    assert_eq!(lines_in_the_pin("link_section"), [276]);
    assert_eq!(lines_in_the_pin("global_asm"), [471]);
    assert_eq!(lines_in_the_pin("no_mangle"), [0_usize; 0]);
    assert_eq!(lines_in_the_pin("export_name"), [0_usize; 0]);
}

#[test]
fn no_mangle_in_an_attribute_is_refused_by_its_name() {
    assert_eq!(
        refusing_in_lib("#[unsafe(no_mangle)]\npub extern \"C\" fn g() {}"),
        ["item 2, unsafe", "item 2, identifiers"]
    );
}

#[test]
fn export_name_in_an_attribute_is_refused_by_its_name() {
    assert_eq!(
        refusing_in_lib("#[unsafe(export_name = \"x\")]\npub extern \"C\" fn g() {}"),
        ["item 2, unsafe", "item 2, identifiers"]
    );
}

#[test]
fn no_mangle_in_cfg_attr_is_refused_by_its_name() {
    assert_eq!(
        refusing_in_lib("#[cfg_attr(all(), unsafe(no_mangle))]\npub extern \"C\" fn g() {}"),
        ["item 2, unsafe", "item 2, identifiers"]
    );
}

#[test]
fn no_mangle_as_a_plain_name_is_refused() {
    assert_eq!(
        refusing_in_lib("pub fn no_mangle() {}"),
        ["item 2, identifiers"]
    );
}

#[test]
fn a_raw_export_name_is_refused_as_its_name() {
    assert_eq!(
        refusing_in_lib("pub fn r#export_name() {}"),
        ["item 2, identifiers"]
    );
}

#[test]
fn no_mangle_in_main_is_refused_by_its_name() {
    let main = format!("{MAIN}\n#[unsafe(no_mangle)]\npub extern \"C\" fn g() {{}}\n");
    let probe = repository(&[("tools/cli/src/main.rs", Some(&main))]);
    assert_eq!(
        printed(&rules::no_listed_identifier(&probe)),
        [format!(
            "tools/cli/src/main.rs:{}: item 2: `no_mangle`",
            after(MAIN)
        )]
    );
}

#[test]
fn export_name_in_the_exception_is_refused_by_its_name() {
    let exception = format!("{PINNED}\n#[unsafe(export_name = \"x\")]\nextern \"C\" fn h() {{}}\n");
    let probe = repository(&[(EXCEPTION, Some(&exception))]);
    assert_eq!(
        printed(&rules::no_listed_identifier(&probe)),
        [format!(
            "{EXCEPTION}:{}: item 2: `export_name`",
            after(PINNED)
        )]
    );
}

#[test]
fn an_init_array_entry_in_main_is_refused_by_link_section() {
    let main = format!("{MAIN}\n{}", entry(".init_array", "start"));
    let line = after(MAIN) + 1;
    assert_eq!(
        counted("tools/cli/src/main.rs", &main),
        [
            format!("tools/cli/src/main.rs:{line}: item 2: `unsafe`, 1 time(s) here, 0 allowed"),
            format!(
                "tools/cli/src/main.rs:{line}: item 2: `link_section`, 1 time(s) here, 0 allowed"
            ),
        ]
    );
}

#[test]
fn an_init_array_entry_in_the_library_is_refused_by_link_section() {
    let library = format!("//! The library.\n\n{}", entry(".init_array", "start"));
    assert_eq!(
        counted("tools/cli/src/lib.rs", &library),
        [
            "tools/cli/src/lib.rs:4: item 2: `unsafe`, 1 time(s) here, 0 allowed",
            "tools/cli/src/lib.rs:4: item 2: `link_section`, 1 time(s) here, 0 allowed",
        ]
    );
}

#[test]
fn link_section_in_cfg_attr_is_refused_by_its_name() {
    let code = in_lib(
        "#[used]\n#[cfg_attr(all(), unsafe(link_section = \".init_array\"))]\nstatic START: extern \"C\" fn() = start;\nextern \"C\" fn start() {}",
    );
    assert_eq!(
        counted("compiler/lib.rs", &code),
        [
            "compiler/lib.rs:6: item 2: `unsafe`, 1 time(s) here, 0 allowed",
            "compiler/lib.rs:6: item 2: `link_section`, 1 time(s) here, 0 allowed",
        ]
    );
}

#[test]
fn a_raw_link_section_is_refused_as_its_name() {
    assert_eq!(
        refusing_in_lib("pub fn r#link_section() {}"),
        ["item 2, unsafe"]
    );
    assert_eq!(
        counted("compiler/lib.rs", &in_lib("pub fn r#link_section() {}")),
        ["compiler/lib.rs:5: item 2: `link_section`, 1 time(s) here, 0 allowed"]
    );
}

#[test]
fn link_section_as_a_plain_name_is_refused() {
    let code = in_lib("pub fn g() {\n    let link_section = 1;\n    let _ = link_section;\n}");
    assert_eq!(
        counted("compiler/lib.rs", &code),
        [
            "compiler/lib.rs:6: item 2: `link_section`, 2 time(s) here, 0 allowed",
            "compiler/lib.rs:7: item 2: `link_section`, 2 time(s) here, 0 allowed",
        ]
    );
}

/// The exception with an entry in `section` added: refused by item 1, and
/// by item 2's counts of `unsafe` and `link_section`.
fn assert_a_second_entry_is_refused(section: &str) {
    let text = format!("{PINNED}\n{}", entry(section, "more"));
    let probe = repository(&[(EXCEPTION, Some(&text))]);
    assert_eq!(refusing(&probe), ["item 1", "item 2, unsafe"], "{section}");
    let findings = rules::unsafe_only_in_the_exception(&probe);
    let said = said(&findings);
    for what in [
        "item 2: `unsafe`, 10 time(s) here, 9 allowed",
        "item 2: `link_section`, 2 time(s) here, 1 allowed",
    ] {
        assert!(said.contains(&what), "{section}: {what} not in {said:?}");
    }
}

#[test]
fn a_preinit_array_entry_in_the_exception_is_refused() {
    assert_a_second_entry_is_refused(".preinit_array");
}

#[test]
fn a_fini_array_entry_in_the_exception_is_refused() {
    assert_a_second_entry_is_refused(".fini_array");
}

#[test]
fn a_tenth_unsafe_in_the_exception_is_refused() {
    let tenth = format!("{PINNED}\nfn g() {{\n    unsafe {{}}\n}}\n");
    let probe = repository(&[(EXCEPTION, Some(&tenth))]);
    let findings = rules::unsafe_only_in_the_exception(&probe);
    assert_eq!(
        said(&findings),
        ["item 2: `unsafe`, 10 time(s) here, 9 allowed"; 10]
    );
}

#[test]
fn a_second_link_section_in_the_exception_is_refused() {
    let second =
        format!("{PINNED}\n#[cfg_attr(any(), link_section = \".fini_array\")]\nfn g() {{}}\n");
    assert_eq!(
        counted(EXCEPTION, &second),
        [
            format!("{EXCEPTION}:276: item 2: `link_section`, 2 time(s) here, 1 allowed"),
            format!(
                "{EXCEPTION}:{}: item 2: `link_section`, 2 time(s) here, 1 allowed",
                after(PINNED)
            ),
        ]
    );
}

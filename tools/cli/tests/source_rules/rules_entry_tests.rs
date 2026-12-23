//! What ADR-0017 U1 changes in item 2 when it amends X3: the exception holds
//! the identifier `global_asm` once, for the entry point of the statically
//! linked command, and no other source holds it. Each case runs on the small
//! repository of `rules_tests`.
//!
//! The rules refused every one of these before, since U1 only loosens one:
//! what a case asks for is the finding that refuses it now (ADR-0017, "How
//! the test of the sources changes"). The first kind, a `global_asm` too
//! many, was seen to fail against the rules before U1, for want of the
//! count's finding. The other two guard what must stay refused, and each was
//! seen to fail with the rule it rests on taken out: item 1's comparison for
//! another template, and the name's place in the list for `asm` and
//! `naked_asm`.

use super::pinned::{EXCEPTION, PINNED};
use super::rules;
use super::rules_start_tests::{after, counted, printed, refusing_in_lib};
use super::rules_tests::{MAIN, in_lib, refusing, repository};

/// Where the entry's template begins in [`PINNED`], and where it ends.
const TEMPLATE_BEGINS: &str = "std::arch::global_asm!(\n";
const TEMPLATE_ENDS: &str = "\n    );\n}\n";

/// The exception with `more` added at its end.
fn exception_with(more: &str) -> String {
    format!("{PINNED}\n{more}\n")
}

/// The exception with the entry's template replaced by `template`.
fn exception_with_template(template: &str) -> String {
    let (before, rest) = PINNED
        .split_once(TEMPLATE_BEGINS)
        .expect("the pinned text holds the entry");
    let (_, after) = rest
        .rsplit_once(TEMPLATE_ENDS)
        .expect("the entry's template ends the module");
    format!("{before}{TEMPLATE_BEGINS}        {template}{TEMPLATE_ENDS}{after}")
}

#[test]
fn a_second_global_asm_in_the_exception_is_refused_by_the_count() {
    let text = exception_with("std::arch::global_asm!(\"\");");
    let probe = repository(&[(EXCEPTION, Some(&text))]);
    assert_eq!(refusing(&probe), ["item 1", "item 2, unsafe"]);
    assert_eq!(
        counted(EXCEPTION, &text),
        [
            format!("{EXCEPTION}:363: item 2: `global_asm`, 2 time(s) here, 1 allowed"),
            format!(
                "{EXCEPTION}:{}: item 2: `global_asm`, 2 time(s) here, 1 allowed",
                after(PINNED)
            ),
        ]
    );
}

#[test]
fn a_global_asm_in_main_is_refused_by_the_count() {
    let main = format!("{MAIN}\nstd::arch::global_asm!(\"\");\n");
    let probe = repository(&[("tools/cli/src/main.rs", Some(&main))]);
    assert_eq!(refusing(&probe), ["item 2, unsafe"]);
    assert_eq!(
        counted("tools/cli/src/main.rs", &main),
        [format!(
            "tools/cli/src/main.rs:{}: item 2: `global_asm`, 1 time(s) here, 0 allowed",
            after(MAIN)
        )]
    );
}

#[test]
fn a_global_asm_through_an_alias_is_refused_by_the_count() {
    let code = "use core::arch::global_asm as ga;\nga!(\"\");";
    assert_eq!(refusing_in_lib(code), ["item 2, unsafe"]);
    assert_eq!(
        counted("compiler/lib.rs", &in_lib(code)),
        ["compiler/lib.rs:5: item 2: `global_asm`, 1 time(s) here, 0 allowed"]
    );
}

#[test]
fn a_raw_global_asm_is_refused_as_its_name() {
    let code = "core::arch::r#global_asm!(\"\");";
    assert_eq!(refusing_in_lib(code), ["item 2, unsafe"]);
    assert_eq!(
        counted("compiler/lib.rs", &in_lib(code)),
        ["compiler/lib.rs:5: item 2: `global_asm`, 1 time(s) here, 0 allowed"]
    );
}

#[test]
fn a_test_beside_the_exception_may_hold_no_global_asm() {
    let beside = "#[test]\nfn t() {}\nstd::arch::global_asm!(\"\");\n";
    assert_eq!(
        counted("tools/cli/xfsz/tests/x.rs", beside),
        ["tools/cli/xfsz/tests/x.rs:3: item 2: `global_asm`, 1 time(s) here, 0 allowed"]
    );
}

#[test]
fn the_entry_with_another_template_is_refused_by_its_text_alone() {
    // The count is still one, and no rule reads a template: only item 1's
    // comparison keeps the assembly in the file that it compares.
    for template in [
        "include_str!(\"entry.s\")",
        "concat!(\"no\", \"p\")",
        "\".include \\\"entry.s\\\"\"",
        "\".incbin \\\"entry.bin\\\"\"",
        "\"nop\"",
    ] {
        let text = exception_with_template(template);
        assert_eq!(
            refusing(&repository(&[(EXCEPTION, Some(&text))])),
            ["item 1"],
            "{template}"
        );
    }
}

#[test]
fn asm_and_naked_asm_in_the_exception_are_refused_by_their_names() {
    for name in ["asm", "naked_asm"] {
        let text = exception_with(&format!("pub fn g() {{ std::arch::{name}!(\"\") }}"));
        let probe = repository(&[(EXCEPTION, Some(&text))]);
        assert_eq!(
            refusing(&probe),
            ["item 1", "item 2, identifiers"],
            "{name}"
        );
        assert_eq!(
            printed(&rules::no_listed_identifier(&probe)),
            [format!("{EXCEPTION}:{}: item 2: `{name}`", after(PINNED))]
        );
    }
}

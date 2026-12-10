//! The lexer's cases, each written by hand from what rustc 1.100.1 does,
//! before the lexer existed. What matters for the rules is which words are
//! code and which are inside a comment or a literal, so most cases put a
//! word after a tricky literal and require it to be seen as code.

use super::lexer::{Kind, Token, is_shebang, lex, normalize};

/// The identifiers of `source`, `r#` taken off, in order.
fn idents(source: &str) -> Vec<&str> {
    lex(source)
        .into_iter()
        .filter(|token| matches!(token.kind, Kind::Ident { .. }))
        .map(|token| token.text)
        .collect()
}

/// The kinds and texts of every token of `source`.
fn tokens(source: &str) -> Vec<(Kind, &str)> {
    lex(source)
        .into_iter()
        .map(|Token { kind, text, .. }| (kind, text))
        .collect()
}

#[test]
fn a_keyword_and_identifiers_are_identifiers() {
    assert_eq!(idents("unsafe { asm!(\"\") }"), ["unsafe", "asm"]);
    assert_eq!(
        idents("let asm_text = include_paths;"),
        ["let", "asm_text", "include_paths"]
    );
    assert_eq!(idents("_ _x x_1"), ["_", "_x", "x_1"]);
}

#[test]
fn line_and_block_comments_are_set_aside_and_block_comments_nest() {
    assert_eq!(idents("// unsafe\nasm"), ["asm"]);
    assert_eq!(
        idents("/* unsafe /* nested unsafe */ still */ asm"),
        ["asm"]
    );
    assert_eq!(idents("/* a /* b */ c */ d /* e */"), ["d"]);
    // Inside a comment, quotes and line comment markers mean nothing.
    assert_eq!(idents("/* \" */ unsafe"), ["unsafe"]);
    assert_eq!(idents("/* // */ unsafe"), ["unsafe"]);
    assert_eq!(idents("// /* \nunsafe"), ["unsafe"]);
}

#[test]
fn strings_are_set_aside_with_their_escapes() {
    assert_eq!(idents("\"unsafe \\\" include\" asm"), ["asm"]);
    assert_eq!(idents("\"\\\\\" asm"), ["asm"]);
    assert_eq!(idents("b\"\\\\\" asm"), ["asm"]);
    assert_eq!(idents("c\"x\\\"y\" asm"), ["asm"]);
    assert_eq!(idents("\"line one\nunsafe\" asm"), ["asm"]);
    // Inside a string a comment marker is text.
    assert_eq!(idents("\"/*\" unsafe \"*/\""), ["unsafe"]);
    assert_eq!(idents("\"//\" unsafe"), ["unsafe"]);
}

#[test]
fn raw_strings_end_at_a_quote_and_as_many_hashes() {
    assert_eq!(idents("r\"\\\" asm"), ["asm"]);
    assert_eq!(idents("r#\"a \"\" unsafe\"# asm"), ["asm"]);
    assert_eq!(idents("r##\"a \"# unsafe\"## asm"), ["asm"]);
    // a05: a raw byte string ends at its second quote; a backslash in it
    // escapes nothing.
    assert_eq!(idents("br\"\\\" asm b\"\\\"\""), ["asm"]);
    assert_eq!(idents("br#\"\"\"# asm"), ["asm"]);
    assert_eq!(idents("cr\"\\\" asm"), ["asm"]);
    assert_eq!(idents("cr##\"\"#\"## asm"), ["asm"]);
}

#[test]
fn a_prefix_only_counts_at_the_start_of_a_token() {
    // `xr"…"` is not a raw string: it is a reserved prefix, an error; the
    // lexer must not take the word apart into `x` and a raw string.
    assert_eq!(idents("r = 1; br; cr; b; c;"), ["r", "br", "cr", "b", "c"]);
    assert_eq!(idents("for r in x {}"), ["for", "r", "in", "x"]);
}

#[test]
fn a_character_literal_is_not_a_lifetime() {
    assert_eq!(idents("'\"' unsafe"), ["unsafe"]);
    assert_eq!(idents("'\\'' unsafe"), ["unsafe"]);
    assert_eq!(idents("'\\\\' unsafe"), ["unsafe"]);
    assert_eq!(idents("'\\u{1F600}' unsafe '\\x7f' asm"), ["unsafe", "asm"]);
    assert_eq!(idents("'é' unsafe"), ["unsafe"]);
    assert_eq!(idents("b'\"' unsafe b'\\'' asm"), ["unsafe", "asm"]);
    assert_eq!(
        tokens("'a' 'a 'static"),
        [
            (Kind::Literal, "'a'"),
            (Kind::Lifetime, "a"),
            (Kind::Lifetime, "static")
        ]
    );
    assert_eq!(
        idents("fn f<'a>(x: &'a str) -> char { 'a' }"),
        ["fn", "f", "x", "str", "char"]
    );
}

#[test]
fn a_lifetime_or_a_label_is_not_an_identifier() {
    assert_eq!(
        idents("'include: loop { break 'include; }"),
        ["loop", "break"]
    );
    assert_eq!(tokens("'r#asm"), [(Kind::Lifetime, "asm")]);
}

#[test]
fn a_raw_identifier_is_the_identifier_of_its_name() {
    // rustc 1.100.1 compiles `r#include!("x.txt")` as `include!`, and
    // reads `#[allow(r#unsafe_code)]` as the lint `unsafe_code`.
    assert_eq!(
        tokens("r#include!(\"x\")"),
        [
            (Kind::Ident { raw: true }, "include"),
            (Kind::Punct, "!"),
            (Kind::Punct, "("),
            (Kind::Literal, "\"x\""),
            (Kind::Punct, ")"),
        ]
    );
    assert_eq!(
        idents("r#unsafe_code r#unsafe r#asm"),
        ["unsafe_code", "unsafe", "asm"]
    );
}

#[test]
fn doc_comments_are_tokens_with_the_text_after_the_marker() {
    assert_eq!(
        tokens("/// a\n//! b\n//// not doc\n///\n//!x"),
        [
            (Kind::OuterDoc, " a"),
            (Kind::InnerDoc, " b"),
            (Kind::OuterDoc, ""),
            (Kind::InnerDoc, "x"),
        ]
    );
}

#[test]
fn block_doc_comments_are_tokens_and_other_block_comments_are_not() {
    assert_eq!(
        tokens("/** a */ /*! b */ /**/ /*** c */ /* d */"),
        [(Kind::BlockDoc, "/** a */"), (Kind::BlockDoc, "/*! b */")]
    );
}

#[test]
fn numbers_keep_their_suffix_and_a_field_after_a_dot_is_an_identifier() {
    assert_eq!(
        idents("1.include 0x1f_u8 asm 1e10 2.5f64 x.0.unsafe"),
        ["include", "asm", "x", "unsafe"]
    );
}

#[test]
fn an_unterminated_literal_or_comment_runs_to_the_end() {
    assert_eq!(idents("asm \"unsafe"), ["asm"]);
    assert_eq!(idents("asm /* unsafe"), ["asm"]);
    assert_eq!(idents("asm r#\"unsafe\""), ["asm"]);
}

#[test]
fn a_quote_that_starts_no_literal_is_punctuation_and_what_follows_is_code() {
    // Not one character between the quotes: rustc rejects it, so nothing
    // after it may be hidden from the rules.
    assert_eq!(idents("' unsafe"), ["unsafe"]);
    assert_eq!(idents("'\\q' unsafe"), ["q", "unsafe"]);
}

#[test]
fn lines_are_counted_and_crlf_is_read_as_rustc_reads_it() {
    let text = normalize("/// a\r\nunsafe\r\n\"x\ny\" asm");
    let lexed = lex(&text);
    assert_eq!(lexed[0].kind, Kind::OuterDoc);
    assert_eq!(lexed[0].text, " a");
    assert_eq!((lexed[1].text, lexed[1].line), ("unsafe", 2));
    assert_eq!((lexed[3].text, lexed[3].line), ("asm", 4));
}

#[test]
fn whitespace_rustc_accepts_separates_identifiers() {
    // U+0085, U+200E and U+2028 are whitespace to rustc.
    assert_eq!(
        idents("x\u{85}include\u{200e}asm\u{2028}unsafe"),
        ["x", "include", "asm", "unsafe"]
    );
}

// The cases below were added after the mutation check of pull request #61:
// each fails on a mutation of the lexer that the cases above let through.

#[test]
fn every_escape_rustc_accepts_in_a_character_ends_at_its_quote() {
    for escape in [
        "\\\"",
        "\\'",
        "\\n",
        "\\\\",
        "\\0",
        "\\t",
        "\\r",
        "\\x41",
        "\\x7f",
        "\\u{41}",
        "\\u{1_F600}",
        "\\u{10FFFF}",
    ] {
        let source = format!("'{escape}' unsafe");
        assert_eq!(
            tokens(&source),
            [
                (Kind::Literal, format!("'{escape}'").as_str()),
                (Kind::Ident { raw: false }, "unsafe")
            ],
            "{source}"
        );
        let byte = format!("b'{escape}' unsafe");
        assert_eq!(idents(&byte), ["unsafe"], "{byte}");
    }
}

#[test]
fn a_character_of_several_bytes_is_one_literal() {
    assert_eq!(
        tokens("'é' 'a' '字' unsafe"),
        [
            (Kind::Literal, "'é'"),
            (Kind::Literal, "'a'"),
            (Kind::Literal, "'字'"),
            (Kind::Ident { raw: false }, "unsafe")
        ]
    );
}

#[test]
fn a_stray_quote_hides_nothing_after_it() {
    assert_eq!(idents("'//unsafe\nasm"), ["asm"]);
    assert_eq!(idents("x'/* unsafe */ asm"), ["x", "asm"]);
}

#[test]
fn an_unterminated_block_comment_ending_in_a_marker_character_runs_to_the_end() {
    for source in [
        "asm /* unsafe *",
        "asm /* unsafe /",
        "asm /*",
        "asm /* *",
        "asm /**",
    ] {
        assert_eq!(idents(source), ["asm"], "{source:?}");
    }
}

#[test]
fn a_raw_string_ends_only_at_a_quote_and_its_hashes() {
    assert_eq!(idents("r#\"a\" unsafe \"# asm"), ["asm"]);
    assert_eq!(idents("br##\"a\"# unsafe \"## asm"), ["asm"]);
}

#[test]
fn each_token_carries_the_line_it_starts_on() {
    let lexed = lex("a\n\"x\n\ny\" b\n/** doc\n*/ c\n\n'\\n'\nr#\"\n\"# d\n//! e");
    let lines: Vec<(Kind, usize)> = lexed.iter().map(|token| (token.kind, token.line)).collect();
    assert_eq!(
        lines,
        [
            (Kind::Ident { raw: false }, 1),
            (Kind::Literal, 2),
            (Kind::Ident { raw: false }, 4),
            (Kind::BlockDoc, 5),
            (Kind::Ident { raw: false }, 6),
            (Kind::Literal, 8),
            (Kind::Literal, 9),
            (Kind::Ident { raw: false }, 10),
            (Kind::InnerDoc, 11),
        ]
    );
}

#[test]
fn the_two_marks_rustc_reads_as_whitespace_are_not_tokens() {
    assert_eq!(
        tokens("a\u{200e}b\u{200f}c"),
        [
            (Kind::Ident { raw: false }, "a"),
            (Kind::Ident { raw: false }, "b"),
            (Kind::Ident { raw: false }, "c")
        ]
    );
}

#[test]
fn an_escape_rustc_rejects_ends_no_character_and_hides_nothing() {
    assert_eq!(idents("'\\xZZ' unsafe"), ["xZZ", "unsafe"]);
    assert_eq!(idents("'\\x4' unsafe"), ["x4", "unsafe"]);
    assert_eq!(idents("'\\u{}' unsafe"), ["u", "unsafe"]);
    assert_eq!(idents("'\\u{ asm }' unsafe"), ["u", "asm", "unsafe"]);
    assert_eq!(idents("'\\u{41' unsafe"), ["u", "unsafe"]);
    assert_eq!(idents("'\\u41' unsafe"), ["u41", "unsafe"]);
    // `\x` takes two hex digits, not one.
    assert_eq!(idents("'\\x4G' unsafe"), ["x4G", "unsafe"]);
    // An escape with no quote after it ends no character, so the string
    // after it is a string.
    assert_eq!(idents("'\\n\"unsafe\" asm"), ["n", "asm"]);
    // A `b'` that begins no byte is a quote, and what follows is read.
    assert_eq!(idents("b'unsafe asm"), ["unsafe", "asm"]);
}

#[test]
fn a_first_line_is_a_shebang_where_rustc_1_100_1_takes_it_as_one() {
    // Each case was compiled by rustc 1.100.1 with `[cfg(any())]` and a
    // `compile_error!` after it: where `#!` began an inner attribute the
    // crate compiled to nothing; where the line was a shebang it was left
    // out (the reviewer of `6be7420`'s R61-2; `try-025c/gate3b/r4-shebang/`).
    let shebangs = [
        "#! /*\n",
        "#!/// c\n[",
        "#!\u{a0}[",
        "#!/*! d */[",
        "#!/bin/sh\n",
        "#!/* c\n[",
        "#!\u{3000}[",
        "#!",
        "#!\n//! a module\n",
    ];
    for source in shebangs {
        assert!(is_shebang(source), "{source:?}");
    }
    let attributes = [
        "#!\n[",
        "#!// c\n[",
        "#!/* c */[",
        "#!\u{200e}[",
        "#!\t[",
        "#!\r\n[",
        "#!\r[",
        "#!\u{85}[",
        "#!/**/[",
        "#!/*** c */[",
        "#!//// c\n[",
        "#!\u{2028}[",
        "#!/* a /* b */ c */[",
        "#![allow(dead_code)]",
    ];
    for source in attributes {
        assert!(!is_shebang(source), "{source:?}");
    }
    for source in ["", "//! A module.\n", "#[test]", " #! /*", "\u{feff}#! /*"] {
        assert!(!is_shebang(source), "{source:?}");
    }
}

#[test]
fn the_four_white_spaces_left_untested_make_no_shebang() {
    // Added after the mutation check of `a156f5c`. Each was compiled by
    // rustc 1.100.1, which took the line as an inner attribute: it warned of
    // the unknown lint `x`, as it does for `#![allow(x)]`, and did not for
    // a no-break space, which makes a shebang (`try-025c/gate3b/r5-shebang/`).
    for source in [
        "#!\u{b}[allow(x)]",
        "#!\u{c}[allow(x)]",
        "#!\u{2029}[allow(x)]",
        "#!\u{200f}[allow(x)]",
    ] {
        assert!(!is_shebang(source), "{source:?}");
    }
}

// The two cases below were added after the mutation check of `786abad`, with
// the mutation agent's inputs. rustc 1.100.1 warned of the unknown lint `x`
// for the first, as for `#![allow(x)]`, and for the second refused the second
// line with "expected item, found `[`", having left the first out
// (`try-025c/gate3b/r6-shebang/`).

#[test]
fn a_bracket_straight_after_a_line_comments_newline_makes_an_attribute() {
    assert!(!is_shebang("#!//c\n[allow(x)]"));
}

#[test]
fn a_no_break_space_before_a_line_comment_makes_a_shebang() {
    // The agent's input, and one that tells apart a reading that takes the
    // no-break space off before it looks for a comment: with `//c`, such a
    // reading's skip ends on the comment's second `/` and still finds no
    // `[`; with `//`, it ends on the comment itself and goes on to the `[`.
    // rustc 1.100.1 refused the second line of both, `[allow(x)]` in place
    // of `[x]`, having left the first out (`try-025c/gate3b/r6-shebang/`).
    assert!(is_shebang("#!\u{a0}//c\n[x]"));
    assert!(is_shebang("#!\u{a0}//\n[x]"));
}

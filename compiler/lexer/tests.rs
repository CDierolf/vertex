//! Tests of the lexer against specification section 2 and the lexical rows
//! of the table in section 6.2.

use super::TokenKind::{
    And, Arrow, Assign, Bool, Colon, Comma, Else, EndOfFile, Equal, False, Fn, Greater,
    GreaterEqual, I64, Identifier, If, Integer, LeftBrace, LeftParen, Less, LessEqual, Let, Minus,
    Mut, Not, NotEqual, Or, Percent, Plus, Return, RightBrace, RightParen, Slash, Star, Terminator,
    True, While,
};
use super::{Token, TokenKind, lex};
use crate::diagnostics::{Kind, Position};

fn tokens(source: &str) -> Vec<Token> {
    lex(source.as_bytes()).unwrap_or_else(|errors| panic!("{source:?} was rejected: {errors:?}"))
}

fn kinds(source: &str) -> Vec<TokenKind> {
    tokens(source).into_iter().map(|token| token.kind).collect()
}

/// Kind, line and column of every diagnostic for `source`.
fn errors(source: &[u8]) -> Vec<(Kind, usize, usize)> {
    match lex(source) {
        Ok(tokens) => panic!("{source:?} was accepted: {tokens:?}"),
        Err(errors) => errors
            .iter()
            .map(|error| (error.kind, error.position.line, error.position.column))
            .collect(),
    }
}

fn name(text: &str) -> TokenKind {
    Identifier(text.to_string())
}

fn terminators(source: &str) -> Vec<Token> {
    tokens(source)
        .into_iter()
        .filter(|token| token.kind == Terminator)
        .collect()
}

// ---- tokens (2.3) ----

#[test]
fn an_empty_file_is_only_end_of_file_at_1_1() {
    let all = tokens("");

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].kind, EndOfFile);
    assert_eq!(all[0].position, Position::START);
    assert_eq!(all[0].len, 0);
}

#[test]
fn every_punctuation_and_operator_token_is_recognised() {
    let source = "( ) { } , : ; -> = == != < <= > >= + - * / % ! && ||";

    let expected = vec![
        LeftParen,
        RightParen,
        LeftBrace,
        RightBrace,
        Comma,
        Colon,
        Terminator,
        Arrow,
        Assign,
        Equal,
        NotEqual,
        Less,
        LessEqual,
        Greater,
        GreaterEqual,
        Plus,
        Minus,
        Star,
        Slash,
        Percent,
        Not,
        And,
        Or,
        EndOfFile,
    ];
    assert_eq!(kinds(source), expected);
}

#[test]
fn operators_are_formed_by_longest_match() {
    assert_eq!(
        kinds("a<=b +"),
        [name("a"), LessEqual, name("b"), Plus, EndOfFile]
    );
    assert_eq!(
        kinds("a< =b +"),
        [name("a"), Less, Assign, name("b"), Plus, EndOfFile]
    );
    assert_eq!(
        kinds("a-->b +"),
        [name("a"), Minus, Arrow, name("b"), Plus, EndOfFile]
    );
    assert_eq!(
        kinds("=== !== >== <=="),
        [
            Equal,
            Assign,
            NotEqual,
            Assign,
            GreaterEqual,
            Assign,
            LessEqual,
            Assign,
            EndOfFile
        ]
    );
    assert_eq!(kinds("&&|| !! +"), [And, Or, Not, Not, Plus, EndOfFile]);
}

#[test]
fn reserved_words_are_their_own_tokens() {
    let source = "fn let mut if else while return true false i64 Bool +";

    let expected = vec![
        Fn, Let, Mut, If, Else, While, Return, True, False, I64, Bool, Plus, EndOfFile,
    ];
    assert_eq!(kinds(source), expected);
}

#[test]
fn words_that_only_resemble_reserved_words_are_identifiers() {
    let source = "Fn bool I64 i64x returnx iff TRUE +";

    let expected = vec![
        name("Fn"),
        name("bool"),
        name("I64"),
        name("i64x"),
        name("returnx"),
        name("iff"),
        name("TRUE"),
        Plus,
        EndOfFile,
    ];
    assert_eq!(kinds(source), expected);
}

#[test]
fn identifiers_may_hold_digits_and_underscores() {
    let source = "_x __ a1 a_b_2 x_ +";

    let expected = vec![
        name("_x"),
        name("__"),
        name("a1"),
        name("a_b_2"),
        name("x_"),
        Plus,
        EndOfFile,
    ];
    assert_eq!(kinds(source), expected);
}

#[test]
fn integer_literals_carry_their_value() {
    let source = "0 7 120 9223372036854775807 +";

    let expected = vec![
        Integer(0),
        Integer(7),
        Integer(120),
        Integer(i64::MAX),
        Plus,
        EndOfFile,
    ];
    assert_eq!(kinds(source), expected);
}

#[test]
fn a_word_ends_where_a_character_outside_the_run_begins() {
    assert_eq!(
        kinds("x1+y"),
        [name("x1"), Plus, name("y"), Terminator, EndOfFile]
    );
    assert_eq!(
        kinds("12)"),
        [Integer(12), RightParen, Terminator, EndOfFile]
    );
}

#[test]
fn a_slash_alone_is_division() {
    assert_eq!(
        kinds("a / b +"),
        [name("a"), Slash, name("b"), Plus, EndOfFile]
    );
}

#[test]
fn a_reserved_word_inside_a_longer_run_is_an_identifier() {
    assert_eq!(
        kinds("_0 i64_ fnx +"),
        [name("_0"), name("i64_"), name("fnx"), Plus, EndOfFile]
    );
}

#[test]
fn a_token_knows_where_it_ends_and_whether_it_was_inserted() {
    let all = tokens("ab;\nc");

    let facts: Vec<(Position, bool)> = all
        .iter()
        .map(|token| (token.end(), token.is_inserted_terminator()))
        .collect();
    assert_eq!(
        facts,
        [
            (Position::new(1, 3), false),
            (Position::new(1, 4), false),
            (Position::new(2, 2), false),
            (Position::new(2, 2), true),
            (Position::new(2, 2), false),
        ]
    );
}

// ---- positions (2.2, 3.1, 6.2) ----

#[test]
fn a_token_records_its_position_and_length() {
    let all = tokens("fn main -> 120 +");

    let places: Vec<(usize, usize, usize)> = all
        .iter()
        .map(|token| (token.position.line, token.position.column, token.len))
        .collect();
    assert_eq!(
        places,
        [
            (1, 1, 2),
            (1, 4, 4),
            (1, 9, 2),
            (1, 12, 3),
            (1, 16, 1),
            (1, 17, 0)
        ]
    );
}

#[test]
fn a_tab_is_one_column() {
    let all = tokens("\t\tx +");

    assert_eq!(all[0].position, Position::new(1, 3));
}

#[test]
fn lines_are_counted_at_line_feeds_with_or_without_a_carriage_return() {
    let all = tokens("a +\nb +\r\nc +");

    let lines: Vec<(TokenKind, usize, usize)> = all
        .into_iter()
        .map(|token| (token.kind, token.position.line, token.position.column))
        .collect();
    assert_eq!(
        lines,
        [
            (name("a"), 1, 1),
            (Plus, 1, 3),
            (name("b"), 2, 1),
            (Plus, 2, 3),
            (name("c"), 3, 1),
            (Plus, 3, 3),
            (EndOfFile, 3, 4),
        ]
    );
}

#[test]
fn end_of_file_is_one_past_the_last_byte() {
    let end = |source: &str| tokens(source).last().map(|token| token.position);

    assert_eq!(end("x +"), Some(Position::new(1, 4)));
    assert_eq!(end("x +\n"), Some(Position::new(2, 1)));
    assert_eq!(end("x +\r\n"), Some(Position::new(2, 1)));
    assert_eq!(end("x +\n  "), Some(Position::new(2, 3)));
}

// ---- comments (2.2) ----

#[test]
fn a_comment_runs_to_the_end_of_its_line() {
    assert_eq!(
        kinds("a + // b c\nd +"),
        [name("a"), Plus, name("d"), Plus, EndOfFile]
    );
}

#[test]
fn a_comment_may_hold_any_code_point() {
    let source = "// é ☃ \u{1} \u{7f} \u{feff} @ & | _ 007 99999999999999999999\nx +";

    assert_eq!(kinds(source), [name("x"), Plus, EndOfFile]);
}

#[test]
fn a_lone_carriage_return_inside_a_comment_does_not_end_it() {
    let all = tokens("// a\rb\nx +");

    assert_eq!(all[0].kind, name("x"));
    assert_eq!(all[0].position, Position::new(2, 1));
}

#[test]
fn a_comment_at_the_end_of_the_file_needs_no_line_break() {
    let all = tokens("x + // done");

    assert_eq!(
        all.last().map(|token| token.position),
        Some(Position::new(1, 12))
    );
}

#[test]
fn a_comment_ends_before_a_carriage_return_line_feed() {
    let all = tokens("// a\r\nx +");

    assert_eq!(all[0].position, Position::new(2, 1));
}

#[test]
fn a_comment_may_start_right_after_a_token() {
    // `a` can end a statement and `+` is on a later line, so a terminator
    // is inserted; `b` is inside the comment.
    assert_eq!(kinds("a//b\n+"), [name("a"), Terminator, Plus, EndOfFile]);
    assert_eq!(kinds("a///b\n+"), [name("a"), Terminator, Plus, EndOfFile]);
    assert_eq!(kinds("+//c\n+"), [Plus, Plus, EndOfFile]);
    assert_eq!(
        kinds("a / / b +"),
        [name("a"), Slash, Slash, name("b"), Plus, EndOfFile]
    );
}

// ---- terminators (2.4) ----

#[test]
fn a_semicolon_is_a_terminator_of_length_1() {
    let all = tokens("x;");

    assert_eq!(all.len(), 3);
    assert_eq!(all[1].kind, Terminator);
    assert_eq!((all[1].position, all[1].len), (Position::new(1, 2), 1));
}

#[test]
fn a_terminator_is_inserted_after_each_token_that_can_end_a_statement() {
    for last in ["x", "1", "true", "false", "i64", "Bool", ")"] {
        let source = format!("{last}\ny +");

        let all = tokens(&source);

        assert_eq!(all[1].kind, Terminator, "after {last}");
        assert_eq!(all[1].len, 0, "after {last}");
    }
}

#[test]
fn no_terminator_is_inserted_after_any_other_token() {
    let others = [
        "fn", "let", "mut", "if", "else", "while", "return", "(", "{", "}", ",", ":", "->", "=",
        "==", "!=", "<", "<=", ">", ">=", "+", "-", "*", "/", "%", "!", "&&", "||",
    ];
    for last in others {
        // The closing parenthesis keeps the depth at zero when `last` is `(`.
        let source = format!("{last}\n) +");

        assert!(terminators(&source).is_empty(), "after {last}");
    }
}

#[test]
fn an_inserted_terminator_sits_on_the_byte_after_its_token() {
    let inserted = terminators("fn main() -> i64\n{ +");

    assert_eq!(inserted.len(), 1);
    assert_eq!(
        (inserted[0].position, inserted[0].len),
        (Position::new(1, 17), 0)
    );
}

#[test]
fn a_line_break_inside_parentheses_is_whitespace() {
    let all = kinds("f(a\n, b\n)\n");

    assert_eq!(
        all,
        [
            name("f"),
            LeftParen,
            name("a"),
            Comma,
            name("b"),
            RightParen,
            Terminator,
            EndOfFile
        ]
    );
}

#[test]
fn a_multi_line_parameter_list_gets_no_terminator() {
    let source = "fn f(\na: i64,\nb: i64\n) -> i64 { return a }\n";

    assert!(terminators(source).is_empty());
}

#[test]
fn parenthesis_depth_does_not_fall_below_zero() {
    let inserted = terminators(") x\ny +");

    assert_eq!(inserted.len(), 1);
    assert_eq!(inserted[0].position, Position::new(1, 4));
}

#[test]
fn depth_counts_every_parenthesis_in_the_file() {
    assert!(terminators("(\nx\ny\n").is_empty());
}

#[test]
fn the_last_token_of_a_file_gets_a_terminator() {
    let all = tokens("return 1");

    assert_eq!(
        kinds("return 1"),
        [Return, Integer(1), Terminator, EndOfFile]
    );
    assert_eq!(all[2].position, Position::new(1, 9));
    assert_eq!(all[3].position, Position::new(1, 9));
}

#[test]
fn a_line_that_starts_with_an_operator_does_not_continue_the_line_before() {
    let all = kinds("x = a\n+ b\n");

    assert_eq!(
        all,
        [
            name("x"),
            Assign,
            name("a"),
            Terminator,
            Plus,
            name("b"),
            Terminator,
            EndOfFile
        ]
    );
}

#[test]
fn a_line_that_ends_in_an_operator_continues() {
    let all = kinds("x = a +\nb\n");

    assert_eq!(
        all,
        [
            name("x"),
            Assign,
            name("a"),
            Plus,
            name("b"),
            Terminator,
            EndOfFile
        ]
    );
}

#[test]
fn a_comment_does_not_affect_insertion() {
    let inserted = terminators("x = 1 // note\ny +");

    assert_eq!(inserted.len(), 1);
    assert_eq!(inserted[0].position, Position::new(1, 6));
}

#[test]
fn blank_lines_insert_nothing_more() {
    assert_eq!(terminators("x\n\n  \n\t\ny +").len(), 1);
}

#[test]
fn a_semicolon_before_the_line_break_is_the_only_terminator() {
    let found = terminators("x = 1;\ny +");

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].len, 1);
}

#[test]
fn a_semicolon_on_its_own_line_follows_an_inserted_terminator() {
    let found = terminators("x = 1\n;\n");

    let shape: Vec<(usize, usize, usize)> = found
        .iter()
        .map(|token| (token.position.line, token.position.column, token.len))
        .collect();
    assert_eq!(shape, [(1, 6, 0), (2, 1, 1)]);
}

#[test]
fn a_closing_brace_and_else_may_be_on_separate_lines() {
    let source = "if c { return 1 }\nelse\n{ return 2 }\n";

    assert!(terminators(source).is_empty());
}

#[test]
fn the_example_program_lexes() {
    let source = include_str!("../../examples/factorial.vtx");

    let all = kinds(source);

    assert_eq!(all[..4], [Fn, name("factorial"), LeftParen, name("n")]);
    assert_eq!(all.last(), Some(&EndOfFile));
    assert!(all.contains(&name("main")));
}

#[test]
fn braces_do_not_change_parenthesis_depth() {
    assert!(terminators("(\n{ x }\ny\n").is_empty());
}

// ---- descriptions for messages ----

#[test]
fn a_token_describes_itself_for_messages() {
    let described: Vec<String> = tokens("fn x 12 ->;\n)")
        .iter()
        .map(Token::describe)
        .collect();

    assert_eq!(
        described,
        [
            "`fn`",
            "`x`",
            "`12`",
            "`->`",
            "`;`",
            "`)`",
            "end of line",
            "end of file"
        ]
    );
}

// ---- decoding (2.1, first phase of 6.2) ----

#[test]
fn invalid_utf8_is_reported_at_the_first_bad_byte() {
    assert_eq!(errors(b"fn main\n  \xff x"), [(Kind::InvalidToken, 2, 3)]);
}

#[test]
fn invalid_utf8_is_an_error_even_inside_a_comment() {
    assert_eq!(errors(b"// \xc3\x28\n"), [(Kind::InvalidToken, 1, 4)]);
}

#[test]
fn a_truncated_sequence_at_the_end_is_invalid_utf8() {
    assert_eq!(errors(b"x \xe2\x82"), [(Kind::InvalidToken, 1, 3)]);
}

#[test]
fn decoding_is_checked_over_the_whole_file_before_lexing() {
    assert_eq!(errors(b"@\n\xff"), [(Kind::InvalidToken, 2, 1)]);
}

// ---- invalid tokens (2.1 to 2.3) ----

#[test]
fn a_code_point_above_ascii_outside_a_comment_is_one_invalid_token() {
    assert_eq!(errors("café = 1".as_bytes()), [(Kind::InvalidToken, 1, 4)]);
    assert_eq!(errors("1é".as_bytes()), [(Kind::InvalidToken, 1, 2)]);
}

#[test]
fn columns_after_a_wide_character_count_bytes() {
    assert_eq!(
        errors("é x @".as_bytes()),
        [(Kind::InvalidToken, 1, 1), (Kind::InvalidToken, 1, 6)]
    );
    assert_eq!(
        errors("☃@".as_bytes()),
        [(Kind::InvalidToken, 1, 1), (Kind::InvalidToken, 1, 4)]
    );
}

#[test]
fn a_byte_order_mark_is_an_invalid_token() {
    assert_eq!(
        errors("\u{feff}fn".as_bytes()),
        [(Kind::InvalidToken, 1, 1)]
    );
}

#[test]
fn control_characters_outside_comments_are_invalid() {
    for control in [
        '\u{0}', '\u{1}', '\u{b}', '\u{c}', '\u{1b}', '\u{7f}', '\u{85}',
    ] {
        let source = format!("x{control}y");

        assert_eq!(
            errors(source.as_bytes()),
            [(Kind::InvalidToken, 1, 2)],
            "{control:?}"
        );
    }
}

#[test]
fn a_carriage_return_without_a_line_feed_is_invalid() {
    assert_eq!(errors(b"x\ry"), [(Kind::InvalidToken, 1, 2)]);
    assert_eq!(errors(b"x\r"), [(Kind::InvalidToken, 1, 2)]);
    assert_eq!(errors(b"x\r\r\n"), [(Kind::InvalidToken, 1, 2)]);
}

#[test]
fn a_single_ampersand_or_bar_is_invalid() {
    assert_eq!(errors(b"a & b"), [(Kind::InvalidToken, 1, 3)]);
    assert_eq!(errors(b"a | b"), [(Kind::InvalidToken, 1, 3)]);
    assert_eq!(errors(b"a &&& b"), [(Kind::InvalidToken, 1, 5)]);
    assert_eq!(errors(b"a ||| b"), [(Kind::InvalidToken, 1, 5)]);
}

#[test]
fn an_underscore_alone_is_invalid() {
    assert_eq!(errors(b"let _ = 1"), [(Kind::InvalidToken, 1, 5)]);
    assert_eq!(errors(b"_"), [(Kind::InvalidToken, 1, 1)]);
}

#[test]
fn a_malformed_number_is_one_invalid_token() {
    for malformed in [
        "007", "123abc", "1_000", "0x10", "00", "0_", "1e5", "9_", "01",
    ] {
        let source = format!("x = {malformed} + 1");

        assert_eq!(
            errors(source.as_bytes()),
            [(Kind::InvalidToken, 1, 5)],
            "{malformed}"
        );
    }
}

#[test]
fn a_character_that_begins_no_token_is_invalid() {
    for stray in [
        '@', '#', '$', '?', '\'', '"', '[', ']', '.', '^', '~', '`', '\\',
    ] {
        let source = format!("x {stray} y");

        assert_eq!(
            errors(source.as_bytes()),
            [(Kind::InvalidToken, 1, 3)],
            "{stray}"
        );
    }
}

// ---- integer range (2.3) ----

#[test]
fn a_literal_above_the_maximum_is_out_of_range() {
    assert_eq!(
        errors(b"9223372036854775808"),
        [(Kind::IntegerOutOfRange, 1, 1)]
    );
    assert_eq!(
        errors(b"x = 18446744073709551616"),
        [(Kind::IntegerOutOfRange, 1, 5)]
    );
    assert_eq!(
        errors(b"1234567890123456789012345678901234567890"),
        [(Kind::IntegerOutOfRange, 1, 1)]
    );
}

#[test]
fn a_malformed_number_is_never_reported_as_out_of_range() {
    for malformed in ["99999999999999999999x", "0000000000000000000000000001"] {
        assert_eq!(
            errors(malformed.as_bytes()),
            [(Kind::InvalidToken, 1, 1)],
            "{malformed}"
        );
    }
}

#[test]
fn the_minimum_cannot_be_written_as_one_literal() {
    assert_eq!(
        errors(b"-9223372036854775808"),
        [(Kind::IntegerOutOfRange, 1, 2)]
    );
}

// ---- several errors (6.2) ----

#[test]
fn every_lexical_error_is_reported_in_source_order() {
    let source = b"@\n  007\n99999999999999999999 &\n_";

    assert_eq!(
        errors(source),
        [
            (Kind::InvalidToken, 1, 1),
            (Kind::InvalidToken, 2, 3),
            (Kind::IntegerOutOfRange, 3, 1),
            (Kind::InvalidToken, 3, 22),
            (Kind::InvalidToken, 4, 1),
        ]
    );
}

// ---- robustness ----

/// Bytes chosen to reach every branch of the lexer, including invalid UTF-8.
const ALPHABET: &[u8] = b"ab_Z09 \t\n\r/(){},:;-=!<>+*%&|@\x00\x7f\xc3\xa9\xe2\xff";

/// A small deterministic generator, so a failure can be reproduced.
fn next(state: &mut u64) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    usize::try_from(*state % 1_000_003).expect("the remainder fits")
}

fn in_source_order(positions: &[Position]) -> bool {
    positions.windows(2).all(|pair| pair[0] <= pair[1])
}

#[test]
fn any_input_gives_a_well_formed_result() {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    for _ in 0..20_000 {
        let length = next(&mut state) % 24;
        let source: Vec<u8> = (0..length)
            .map(|_| ALPHABET[next(&mut state) % ALPHABET.len()])
            .collect();

        match lex(&source) {
            Ok(all) => {
                let positions: Vec<Position> = all.iter().map(|token| token.position).collect();
                let ends = all.iter().filter(|token| token.kind == EndOfFile).count();
                assert!(in_source_order(&positions), "{source:?}");
                assert_eq!(
                    all.last().map(|token| &token.kind),
                    Some(&EndOfFile),
                    "{source:?}"
                );
                assert_eq!(ends, 1, "{source:?}");
            }
            Err(found) => {
                let positions: Vec<Position> = found.iter().map(|error| error.position).collect();
                assert!(!found.is_empty(), "{source:?}");
                assert!(in_source_order(&positions), "{source:?}");
                assert!(
                    found.iter().all(|error| matches!(
                        error.kind,
                        Kind::InvalidToken | Kind::IntegerOutOfRange
                    )),
                    "{source:?}"
                );
            }
        }
    }
}

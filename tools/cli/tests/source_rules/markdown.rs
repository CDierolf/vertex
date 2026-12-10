//! Item 4's reading of one run of doc comment lines: the rules of
//! ADR-0011's item 4, each a check of one line, or of a line and the one
//! before it, with the one state a fenced block needs.
//!
//! This is not a Markdown reader. rustdoc joins an item's runs into one
//! documentation, takes the same number of leading spaces off every line
//! that has text, and reads the result as CommonMark (pulldown-cmark). The
//! rules are chosen so that a run that keeps them can hold no code block
//! rustdoc would compile, read on its own or joined to others in any order,
//! and so that what they cannot place is refused:
//!
//! - every line with text begins with a space, so rustdoc takes at least
//!   one off, and the reading below takes off exactly one: taking off more
//!   moves every line left by the same amount, which makes no code block
//!   that these rules let through;
//! - no tab, so columns are spaces;
//! - a fence is tagged `text` and nothing else, is closed in its run, holds
//!   no line indented less than its opening line, and is not opened on a
//!   list marker's line; a fence line is indented at most three columns;
//! - no line begins with `<` or `>`, after its spaces and list markers, so
//!   there is no HTML block and no block quote;
//! - no list marker is followed by five spaces or more and then text, which
//!   would open an indented code block in the item;
//! - a line indented four columns or more, outside a fence, follows a
//!   plain line, one that begins with a letter or with a backtick that does
//!   not begin a fence: it then continues that line's paragraph, which an
//!   indented code block cannot interrupt.
//!
//! Each line is read once, and so is each run: the time is linear in the
//! length of the run.

/// A fence open in the run: its character, its length, the indentation of
/// its opening line, the line's index, and whether that line was refused.
struct Fence {
    character: char,
    length: usize,
    indent: usize,
    opened_at: usize,
    refused: bool,
}

/// The lines of `lines` that item 4 refuses, by index, with why. Each line
/// is the text after its `///` or `//!`, one run of them in order.
pub fn refused(lines: &[&str]) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let mut fence: Option<Fence> = None;
    let mut after_plain = false;
    for (index, text) in lines.iter().enumerate() {
        let refusal = line(index, text, &mut fence, after_plain);
        // A line in a fence never makes the next line's case: the next is
        // in the fence too, or follows the closing line, which is not plain.
        after_plain = refusal.is_none() && is_plain(text);
        if let Some(what) = refusal {
            found.push((index, what.to_owned()));
        }
    }
    if let Some(open) = fence.filter(|open| !open.refused) {
        found.push((
            open.opened_at,
            "a code fence not closed in its run of doc comments".to_owned(),
        ));
    }
    found
}

/// What the rules refuse in the line `text`, at `index`, if anything, with
/// the fence it leaves open.
fn line(
    index: usize,
    text: &str,
    fence: &mut Option<Fence>,
    after_plain: bool,
) -> Option<&'static str> {
    if text.contains('\t') {
        return Some("a tab in a doc comment");
    }
    if text.trim().is_empty() {
        return None;
    }
    let Some(body) = text.strip_prefix(' ') else {
        return Some("a doc comment whose text does not begin with a space");
    };
    let rest = body.trim_start_matches(' ');
    let indent = body.len() - rest.len();
    if let Some(open) = fence {
        let refusal = in_fence(open, rest, indent);
        if closes(open, rest, indent) {
            *fence = None;
        }
        return refusal;
    }
    let (inner, markers, wide) = after_list_markers(rest);
    if wide {
        return Some("a list marker followed by five spaces or more and text");
    }
    if inner.starts_with(['<', '>']) {
        return Some("a line that begins with `<` or `>`");
    }
    if let Some((character, length)) = fence_run(inner) {
        if indent >= 4 {
            return Some("a code fence line indented four columns or more");
        }
        let info = inner[length..].trim_matches(' ');
        let refusal = if markers > 0 {
            Some("a code fence opened on a list marker's line")
        } else if info != "text" {
            Some("a code fence tagged other than `text`")
        } else {
            None
        };
        *fence = Some(Fence {
            character,
            length,
            indent,
            opened_at: index,
            refused: refusal.is_some(),
        });
        return refusal;
    }
    if indent >= 4 && !after_plain {
        return Some("a line indented four columns or more after a line that is not plain text");
    }
    None
}

/// What the rules refuse in a line inside an open fence.
fn in_fence(open: &Fence, rest: &str, indent: usize) -> Option<&'static str> {
    if indent >= 4 && fence_run(rest).is_some() {
        Some("a code fence line indented four columns or more")
    } else if indent < open.indent {
        Some("a line of a code fence indented less than its opening line")
    } else {
        None
    }
}

/// Whether the line closes `open`: its character, at least as many, at
/// most three columns in, and nothing after them but spaces.
fn closes(open: &Fence, rest: &str, indent: usize) -> bool {
    fence_run(rest).is_some_and(|(character, length)| {
        indent < 4
            && character == open.character
            && length >= open.length
            && rest[length..].trim_matches(' ').is_empty()
    })
}

/// The character and length of the run of three or more backticks or
/// tildes `text` begins with, if it does.
fn fence_run(text: &str) -> Option<(char, usize)> {
    let character = text.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let length = text.len() - text.trim_start_matches(character).len();
    (length >= 3).then_some((character, length))
}

/// `text` after the list markers it begins with, each a `-`, `+` or `*`,
/// or one to nine digits and a `.` or `)`, followed by a space; how many
/// there were; and whether one was followed by five spaces or more and then
/// text. A marker at the end of a line is not taken off: what is left then
/// begins with neither `<`, `>` nor a fence, as an empty one does.
fn after_list_markers(text: &str) -> (&str, usize, bool) {
    let mut rest = text;
    let mut markers = 0;
    let mut wide = false;
    while let Some(after) = list_marker(rest) {
        let inner = after.trim_start_matches(' ');
        wide |= after.len() - inner.len() >= 5 && !inner.is_empty();
        markers += 1;
        rest = inner;
    }
    (rest, markers, wide)
}

/// What follows the list marker `text` begins with, if it begins with one.
fn list_marker(text: &str) -> Option<&str> {
    let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let marker = match digits {
        0 if text.starts_with(['-', '+', '*']) => 1,
        1..=9 if text[digits..].starts_with(['.', ')']) => digits + 1,
        _ => return None,
    };
    let after = &text[marker..];
    after.starts_with(' ').then_some(after)
}

/// Whether the line `text` is plain: after its spaces it begins with a
/// letter, or with a backtick that does not begin a fence. Such a line is a
/// paragraph's, so the next line, however indented, continues it.
fn is_plain(text: &str) -> bool {
    let rest = text.trim_start_matches(' ');
    match rest.chars().next() {
        Some('`') => fence_run(rest).is_none(),
        Some(c) => c.is_alphabetic(),
        None => false,
    }
}

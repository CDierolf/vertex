//! Where one item's documentation opens a code block that rustdoc would
//! compile: a fenced block not tagged `text`, or an indented code block
//! (item 4 of ADR-0011's check).
//!
//! rustdoc reads markdown with pulldown-cmark, which follows CommonMark.
//! This reads the block structure the way CommonMark's specification
//! (0.31.2) describes it: block quotes, list items, paragraphs and their
//! lazy continuation, headings, thematic breaks, fences, indented code and
//! HTML blocks. It needs no more, since inline content cannot hold a block.
//!
//! Where it could read a line otherwise than pulldown-cmark, it takes the
//! reading that refuses more:
//! - a line that may open an HTML block whose kind depends on the list of
//!   tag names or on the grammar of a complete tag (kinds 6 and 7) is read
//!   both ways, and a block found in either reading is refused;
//! - footnote definitions and tables, extensions rustdoc turns on, are read
//!   as paragraphs, so an indented line in a footnote is refused as code;
//! - every fence not tagged exactly `text` is refused, whether rustdoc
//!   would compile it or not (`sh`, `toml`, `ignore`: ADR-0011, N3).

/// A code block found: the line it opens on, counted from 0, and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The line, counted from 0 in the lines given.
    pub line: usize,
    /// What the block is.
    pub what: String,
}

/// The most readings followed at once. A documentation with more lines
/// that may open an HTML block, each unresolved, is refused.
const MOST_READINGS: usize = 64;

/// The tag names of an HTML block of kind 6, both lists: CommonMark 0.30's
/// (with `source`) and 0.31.2's (with `search`).
const BLOCK_TAGS: [&str; 64] = [
    "address",
    "article",
    "aside",
    "base",
    "basefont",
    "blockquote",
    "body",
    "caption",
    "center",
    "col",
    "colgroup",
    "dd",
    "details",
    "dialog",
    "dir",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "frame",
    "frameset",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "header",
    "hr",
    "html",
    "iframe",
    "legend",
    "li",
    "link",
    "main",
    "menu",
    "menuitem",
    "nav",
    "noframes",
    "ol",
    "optgroup",
    "option",
    "p",
    "param",
    "search",
    "section",
    "source",
    "summary",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "title",
    "tr",
    "track",
    "ul",
    "xmp",
];

#[derive(Debug, Clone, PartialEq, Eq)]
enum Container {
    Quote,
    Item {
        /// Columns the item's content is indented by, from where the item's
        /// line starts inside the containers around it.
        width: usize,
        /// The item's first line had nothing after the marker.
        blank_start: bool,
        /// A line other than blank has been put in it.
        has_content: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HtmlEnd {
    /// Kind 1: a line holding `</pre>`, `</script>`, `</style>` or
    /// `</textarea>`.
    RawTag,
    /// Kinds 2 to 5: a line holding this.
    Holding(&'static str),
    /// Kinds 6 and 7: a blank line.
    Blank,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Leaf {
    None,
    Paragraph,
    Fence { mark: u8, length: usize },
    Code,
    Html(HtmlEnd),
}

/// The open blocks after a line.
#[derive(Debug, Clone, PartialEq, Eq)]
struct State {
    containers: Vec<Container>,
    leaf: Leaf,
}

/// The code blocks that `lines`, one item's documentation as rustdoc has
/// unindented it, open, at most one for each line.
pub fn compiled_blocks(lines: &[&str]) -> Vec<Block> {
    let mut readings = vec![State {
        containers: Vec::new(),
        leaf: Leaf::None,
    }];
    let mut found = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let line = expand_tabs(line);
        let mut next: Vec<State> = Vec::new();
        let mut what = None;
        for state in readings {
            for (state, block) in step(state, &line) {
                what = what.or(block);
                if !next.contains(&state) {
                    next.push(state);
                }
            }
        }
        if next.len() > MOST_READINGS {
            what = what.or_else(|| {
                Some(format!(
                    "more than {MOST_READINGS} readings of possible HTML blocks"
                ))
            });
            next.truncate(MOST_READINGS);
        }
        if let Some(what) = what {
            found.push(Block { line: index, what });
        }
        readings = next;
    }
    found
}

/// `line` with each tab replaced by the spaces up to the next multiple of
/// four columns, as CommonMark reads indentation.
fn expand_tabs(line: &str) -> String {
    let mut expanded = String::with_capacity(line.len());
    let mut column = 0;
    for c in line.chars() {
        if c == '\t' {
            let width = 4 - column % 4;
            expanded.extend(std::iter::repeat_n(' ', width));
            column += width;
        } else {
            expanded.push(c);
            column += 1;
        }
    }
    expanded
}

fn spaces(text: &str) -> usize {
    text.len() - text.trim_start_matches(' ').len()
}

fn is_blank(text: &str) -> bool {
    text.bytes().all(|byte| byte == b' ')
}

/// Every reading of the blocks open after `line`, given `state` before it,
/// each with the code block the line opens in that reading, if any.
fn step(mut state: State, line: &str) -> Vec<(State, Option<String>)> {
    let (matched, column) = match_containers(&state, line);
    let all = matched == state.containers.len();
    if continues_leaf(&mut state, &line[column..], all) {
        return vec![(state, None)];
    }
    state.containers.truncate(matched);
    if !all || state.leaf != Leaf::Paragraph {
        state.leaf = Leaf::None;
    }
    open_blocks(state, line, column)
}

/// Whether the open leaf block takes `rest`, what follows the markers of
/// the containers the line continues (`all` of them, or fewer), and closes
/// it if `rest` ends it.
fn continues_leaf(state: &mut State, rest: &str, all: bool) -> bool {
    let blank = is_blank(rest);
    match state.leaf {
        Leaf::Fence { mark, length } if all => {
            if closes_fence(rest, mark, length) {
                state.leaf = Leaf::None;
            }
            true
        }
        Leaf::Html(end) if all => {
            if ends_html(rest, end, blank) {
                state.leaf = Leaf::None;
            }
            true
        }
        Leaf::Code => all && (blank || spaces(rest) >= 4),
        Leaf::Paragraph => !all && !blank && !interrupts_paragraph(rest),
        _ => false,
    }
}

/// The blocks that `line`, from `column` on, opens: containers, then one
/// leaf block or the continuation of a paragraph. Each reading comes with
/// the code block it opens, if any.
fn open_blocks(mut state: State, line: &str, mut column: usize) -> Vec<(State, Option<String>)> {
    let mut readings = Vec::new();
    let mut found = None;
    loop {
        let rest = &line[column..];
        let indent = spaces(rest);
        let paragraph = state.leaf == Leaf::Paragraph;
        if is_blank(rest) {
            if paragraph {
                state.leaf = Leaf::None;
            }
            break;
        }
        if indent >= 4 {
            if !paragraph {
                found = Some("an indented code block".to_owned());
                state.leaf = Leaf::Code;
                mark_content(&mut state);
            }
            break;
        }
        let body = &rest[indent..];
        if body.starts_with('>') {
            state.containers.push(Container::Quote);
            state.leaf = Leaf::None;
            column += indent + 1;
            if line[column..].starts_with(' ') {
                column += 1;
            }
            continue;
        }
        if let Some((leaf, opened)) = leaf_start(body, paragraph) {
            found = found.or(opened);
            state.leaf = leaf;
        } else if let Some(item) = list_item(body, paragraph) {
            state.leaf = Leaf::None;
            column += open_item(&mut state, indent, item);
            if item.blank_after {
                break;
            }
            continue;
        } else {
            if maybe_html_block(body, paragraph) {
                let mut html = state.clone();
                html.leaf = Leaf::Html(HtmlEnd::Blank);
                mark_content(&mut html);
                readings.push((html, found.clone()));
            }
            state.leaf = Leaf::Paragraph;
        }
        mark_content(&mut state);
        break;
    }
    readings.push((state, found));
    readings
}

/// The leaf block that `body` starts, if it starts a fence, an HTML block
/// of kinds 1 to 5, a heading or a thematic break, with the code block it
/// opens: a fence not tagged `text`.
fn leaf_start(body: &str, paragraph: bool) -> Option<(Leaf, Option<String>)> {
    if let Some((mark, length, info)) = fence_opening(body) {
        let opened = match info {
            "text" => None,
            "" => Some("a code fence with no tag, not `text`".to_owned()),
            _ => Some(format!("a code fence tagged `{info}`, not `text`")),
        };
        return Some((Leaf::Fence { mark, length }, opened));
    }
    if let Some(end) = html_start(body) {
        let leaf = if ends_html(body, end, false) {
            Leaf::None
        } else {
            Leaf::Html(end)
        };
        return Some((leaf, None));
    }
    let ends = paragraph && setext_underline(body) || atx_heading(body) || thematic_break(body);
    ends.then_some((Leaf::None, None))
}

/// How many of the open containers `line` continues, and the column after
/// their markers.
fn match_containers(state: &State, line: &str) -> (usize, usize) {
    let mut column = 0;
    let mut matched = 0;
    for container in &state.containers {
        let rest = &line[column..];
        let indent = spaces(rest);
        match container {
            Container::Quote => {
                if indent > 3 || !rest[indent..].starts_with('>') {
                    break;
                }
                column += indent + 1;
                if line[column..].starts_with(' ') {
                    column += 1;
                }
            }
            Container::Item {
                width,
                blank_start,
                has_content,
            } => {
                if is_blank(rest) {
                    if *blank_start && !*has_content {
                        break;
                    }
                } else if indent >= *width {
                    column += width;
                } else {
                    break;
                }
            }
        }
        matched += 1;
    }
    (matched, column)
}

fn mark_content(state: &mut State) {
    for container in &mut state.containers {
        if let Container::Item { has_content, .. } = container {
            *has_content = true;
        }
    }
}

/// A list item's marker: its length, the spaces after it, and whether
/// nothing follows them.
#[derive(Debug, Clone, Copy)]
struct ItemStart {
    marker: usize,
    padding: usize,
    blank_after: bool,
}

/// Opens the item `item`, whose marker is `indent` columns in, and gives the
/// columns from there to where its content starts on this line.
fn open_item(state: &mut State, indent: usize, item: ItemStart) -> usize {
    let (width, advance) = if item.blank_after {
        (indent + item.marker + 1, indent + item.marker)
    } else if item.padding >= 5 {
        // The content begins with indented code: one space belongs to the
        // marker, and the rest is the code's indentation.
        (indent + item.marker + 1, indent + item.marker + 1)
    } else {
        let width = indent + item.marker + item.padding;
        (width, width)
    };
    mark_content(state);
    state.containers.push(Container::Item {
        width,
        blank_start: item.blank_after,
        has_content: false,
    });
    advance
}

/// A list item's marker at the start of `body`: a bullet, or one to nine
/// digits and `.` or `)`, then a space or the end of the line. When it would
/// interrupt a paragraph it must not be empty, and an ordered one must
/// start at 1.
fn list_item(body: &str, interrupting: bool) -> Option<ItemStart> {
    let bytes = body.as_bytes();
    let marker = if matches!(bytes.first(), Some(b'-' | b'+' | b'*')) {
        1
    } else {
        let digits = bytes
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if !(1..=9).contains(&digits) || !matches!(bytes.get(digits), Some(b'.' | b')')) {
            return None;
        }
        if interrupting && body[..digits].trim_start_matches('0') != "1" {
            return None;
        }
        digits + 1
    };
    let after = &body[marker..];
    if !after.is_empty() && !after.starts_with(' ') {
        return None;
    }
    let blank_after = is_blank(after);
    if interrupting && blank_after {
        return None;
    }
    Some(ItemStart {
        marker,
        padding: spaces(after),
        blank_after,
    })
}

/// A fence's opening: the character, how many, and the info string,
/// trimmed. A backtick fence's info string has no backtick.
fn fence_opening(body: &str) -> Option<(u8, usize, &str)> {
    let mark = *body.as_bytes().first()?;
    if mark != b'`' && mark != b'~' {
        return None;
    }
    let length = body.bytes().take_while(|byte| *byte == mark).count();
    let info = body[length..].trim_matches(' ');
    if length < 3 || (mark == b'`' && info.contains('`')) {
        return None;
    }
    Some((mark, length, info))
}

/// Whether `rest` closes a fence of `length` or more `mark`s: at most three
/// spaces in, then the run, then nothing but spaces.
fn closes_fence(rest: &str, mark: u8, length: usize) -> bool {
    let indent = spaces(rest);
    let body = &rest[indent..];
    let run = body.bytes().take_while(|byte| *byte == mark).count();
    indent <= 3 && run >= length && is_blank(&body[run..])
}

fn atx_heading(body: &str) -> bool {
    let hashes = body.bytes().take_while(|byte| *byte == b'#').count();
    (1..=6).contains(&hashes) && (body.len() == hashes || body[hashes..].starts_with(' '))
}

fn setext_underline(body: &str) -> bool {
    let trimmed = body.trim_end_matches(' ');
    !trimmed.is_empty()
        && (trimmed.bytes().all(|byte| byte == b'=') || trimmed.bytes().all(|byte| byte == b'-'))
}

fn thematic_break(body: &str) -> bool {
    let Some(&mark) = body.as_bytes().first() else {
        return false;
    };
    if !matches!(mark, b'*' | b'-' | b'_') {
        return false;
    }
    let marks = body.bytes().filter(|byte| *byte == mark).count();
    marks >= 3 && body.bytes().all(|byte| byte == mark || byte == b' ')
}

/// Whether a line that the open containers do not continue would start a
/// block of its own rather than continue a paragraph lazily.
fn interrupts_paragraph(rest: &str) -> bool {
    let indent = spaces(rest);
    if indent >= 4 {
        return false;
    }
    let body = &rest[indent..];
    body.starts_with('>')
        || fence_opening(body).is_some()
        || html_start(body).is_some()
        || maybe_html_block(body, false) && tag_name(body).is_some_and(is_block_tag)
        || atx_heading(body)
        || thematic_break(body)
        || list_item(body, true).is_some()
}

/// The kinds of HTML block, 1 to 5, whose start CommonMark gives by a fixed
/// prefix: what ends each. They interrupt a paragraph.
fn html_start(body: &str) -> Option<HtmlEnd> {
    let lower = body.to_ascii_lowercase();
    let raw = ["<script", "<pre", "<style", "<textarea"]
        .iter()
        .any(|tag| {
            lower
                .strip_prefix(tag)
                .is_some_and(|after| after.is_empty() || after.starts_with([' ', '>']))
        });
    if raw {
        Some(HtmlEnd::RawTag)
    } else if lower.starts_with("<!--") {
        Some(HtmlEnd::Holding("-->"))
    } else if lower.starts_with("<?") {
        Some(HtmlEnd::Holding("?>"))
    } else if lower.starts_with("<![cdata[") {
        Some(HtmlEnd::Holding("]]>"))
    } else if lower.starts_with("<!") && lower[2..].starts_with(|c: char| c.is_ascii_alphabetic()) {
        Some(HtmlEnd::Holding(">"))
    } else {
        None
    }
}

fn ends_html(text: &str, end: HtmlEnd, blank: bool) -> bool {
    let lower = text.to_ascii_lowercase();
    match end {
        HtmlEnd::RawTag => ["</script>", "</pre>", "</style>", "</textarea>"]
            .iter()
            .any(|tag| lower.contains(tag)),
        HtmlEnd::Holding(marker) => lower.contains(marker),
        HtmlEnd::Blank => blank,
    }
}

/// The tag name after `<` or `</`, in lower case.
fn tag_name(body: &str) -> Option<String> {
    let after = body.strip_prefix("</").or_else(|| body.strip_prefix('<'))?;
    let length = after
        .bytes()
        .take_while(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
        .count();
    let name = &after[..length];
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        .then(|| name.to_ascii_lowercase())
}

fn is_block_tag(name: String) -> bool {
    BLOCK_TAGS.contains(&name.as_str())
}

/// Whether `body` may open an HTML block of kind 6 (a block tag name,
/// which may interrupt a paragraph) or 7 (any other complete tag alone on
/// its line, which may not). Both are read both ways.
fn maybe_html_block(body: &str, paragraph: bool) -> bool {
    match tag_name(body) {
        Some(name) => !paragraph || is_block_tag(name),
        None => false,
    }
}

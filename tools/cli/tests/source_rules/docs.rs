//! Each item's documentation, put together from its doc comments as rustdoc
//! puts it together, and read by [`super::markdown`] for code blocks
//! (item 4 of ADR-0011's check).
//!
//! rustdoc's documentation of an item is its outer doc comments (`///`),
//! attributes and plain comments between them, followed by its inner ones
//! (`//!`) at the start of its body or of its module's file. rustdoc then
//! takes off every line the least indentation of its lines that are not
//! blank (`unindent_doc_fragments`; a tab counts as one), and reads the
//! result as markdown. This module reads:
//!
//! - every run of `///` alone, and every run of `//!` alone, wherever it
//!   stands, even where rustc would refuse it or rustdoc never look;
//! - a run of `///` with the run of `//!` at the start of the next `{`
//!   block opened at the same depth, before a `;` at that depth: the body
//!   of the item it documents, or a later one, which only refuses more;
//! - a run of `///` before `mod name;` with the run of `//!` at the start of
//!   each file that could be that module, read as if the file were and were
//!   not the root of its directory (`main.rs`, `lib.rs`, `mod.rs`).
//!
//! Each of those is read with what rustdoc would take off, and also with up
//! to four columns less, down to none: lines that a macro puts together
//! with a line indented less are taken off less (`#[doc]` fragments and
//! `///` fragments together, see `unindent_doc_fragments`). A documentation
//! whose every line is indented four columns or more is then refused.

use super::Finding;
use super::lexer::{Kind, Token, lex, normalize};
use super::markdown::compiled_blocks;
use std::collections::BTreeMap;

/// The most columns less than rustdoc's that a documentation is also read
/// with. Four more columns make the first line that is not blank indented
/// code, so more than that changes nothing in whether it is refused.
const MOST_LESS: usize = 4;

/// One line of documentation: where it is, and its text after the marker.
#[derive(Debug, Clone, Copy)]
struct DocLine<'s> {
    file: &'s str,
    line: usize,
    text: &'s str,
}

/// What [`scan`] finds in one file.
#[derive(Debug, Default)]
struct FileDocs<'s> {
    /// The runs of doc comments, `///` or `//!`, in the order they are in.
    runs: Vec<Vec<DocLine<'s>>>,
    /// Pairs of runs, `///` then `//!`, read together.
    together: Vec<(usize, usize)>,
    /// Runs of `///` before `mod name;`, with the files that module could be.
    modules: Vec<(usize, Vec<String>)>,
    /// The run of `//!` at the start of the file.
    leading: Option<usize>,
}

/// One open delimiter while scanning.
#[derive(Debug)]
struct Frame<'s> {
    /// The run of `///` pending at the depth where this `{` was opened.
    opener: Option<usize>,
    /// The name of the inline module this `{` opens.
    module: Option<&'s str>,
}

/// Where the documentation in `sources`, files by their path relative to
/// the repository's root, opens a code block that rustdoc would compile, at
/// most one finding for each line, in the order of files and lines.
pub fn compiled_blocks_in(sources: &BTreeMap<String, String>) -> Vec<Finding> {
    let texts: BTreeMap<&str, String> = sources
        .iter()
        .map(|(path, text)| (path.as_str(), normalize(text)))
        .collect();
    let tokens: BTreeMap<&str, Vec<Token<'_>>> = texts
        .iter()
        .map(|(path, text)| (*path, lex(text)))
        .collect();
    let scanned: BTreeMap<&str, FileDocs<'_>> = tokens
        .iter()
        .map(|(path, tokens)| (*path, scan(path, tokens)))
        .collect();
    let mut found = BTreeMap::new();
    for docs in scanned.values() {
        for run in &docs.runs {
            read(run, "", &mut found);
        }
        for (outer, inner) in &docs.together {
            let lines = [docs.runs[*outer].as_slice(), docs.runs[*inner].as_slice()].concat();
            read(&lines, ", read with the body's `//!`", &mut found);
        }
        for (outer, candidates) in &docs.modules {
            for candidate in candidates {
                let Some(inner) = scanned
                    .get(candidate.as_str())
                    .and_then(|file| file.leading.map(|run| file.runs[run].as_slice()))
                else {
                    continue;
                };
                let lines = [docs.runs[*outer].as_slice(), inner].concat();
                let note = format!(", read with the `//!` of {candidate}");
                read(&lines, &note, &mut found);
            }
        }
    }
    found.into_values().collect()
}

/// Reads `lines` as one documentation, with what rustdoc takes off and with
/// up to [`MOST_LESS`] columns less, and adds what it finds to `found`.
fn read(lines: &[DocLine<'_>], note: &str, found: &mut BTreeMap<(String, usize), Finding>) {
    let Some(least) = lines
        .iter()
        .filter(|line| !is_blank(line.text))
        .map(|line| indentation(line.text))
        .min()
    else {
        return;
    };
    for taken in (least.saturating_sub(MOST_LESS)..=least).rev() {
        let texts: Vec<&str> = lines
            .iter()
            .map(|line| {
                if is_blank(line.text) {
                    line.text
                } else {
                    &line.text[taken..]
                }
            })
            .collect();
        for block in compiled_blocks(&texts) {
            let DocLine { file, line, .. } = lines[block.line];
            found.entry((file.to_owned(), line)).or_insert_with(|| {
                let what = format!("item 4: {} in a documentation{note}", block.what);
                Finding::at(file, line, what)
            });
        }
    }
}

/// Whether rustdoc counts `text` as blank: only whitespace.
fn is_blank(text: &str) -> bool {
    text.chars().all(char::is_whitespace)
}

/// The spaces and tabs `text` starts with, each one byte.
fn indentation(text: &str) -> usize {
    text.bytes()
        .take_while(|byte| *byte == b' ' || *byte == b'\t')
        .count()
}

fn is_punct(token: Option<&Token<'_>>, text: &str) -> bool {
    token.is_some_and(|token| token.kind == Kind::Punct && token.text == text)
}

fn is_word(token: Option<&Token<'_>>, text: &str) -> bool {
    token.is_some_and(|token| token.kind == Kind::Ident { raw: false } && token.text == text)
}

fn name_of<'s>(token: Option<&Token<'s>>) -> Option<&'s str> {
    token.and_then(|token| matches!(token.kind, Kind::Ident { .. }).then_some(token.text))
}

/// The index after the attribute at `at`, `#[...]` or `#![...]`, if one
/// starts there. An attribute that does not end runs to the end.
fn attribute_end(tokens: &[Token<'_>], at: usize) -> Option<usize> {
    if !is_punct(tokens.get(at), "#") {
        return None;
    }
    let open = if is_punct(tokens.get(at + 1), "!") {
        at + 2
    } else {
        at + 1
    };
    if !is_punct(tokens.get(open), "[") {
        return None;
    }
    let mut depth = 0_usize;
    for (index, token) in tokens.iter().enumerate().skip(open) {
        match (token.kind, token.text) {
            (Kind::Punct, "[") => depth += 1,
            (Kind::Punct, "]") => {
                depth -= 1;
                if depth == 0 {
                    return Some(index + 1);
                }
            }
            _ => {}
        }
    }
    Some(tokens.len())
}

/// The index after the attributes that start at `at`, if any.
fn after_attributes(tokens: &[Token<'_>], mut at: usize) -> usize {
    while let Some(end) = attribute_end(tokens, at) {
        at = end;
    }
    at
}

/// The run of doc comments of `kind` that starts at `at`, attributes
/// between them included, and the index after its last doc comment.
fn collect<'s>(
    file: &'s str,
    tokens: &[Token<'s>],
    at: usize,
    kind: Kind,
) -> (Vec<DocLine<'s>>, usize) {
    let mut lines = Vec::new();
    let mut next = at;
    let mut index = at;
    while let Some(token) = tokens.get(index) {
        if token.kind == kind {
            lines.push(DocLine {
                file,
                line: token.line,
                text: token.text,
            });
            index += 1;
            next = index;
        } else if attribute_end(tokens, index).is_some() {
            index = after_attributes(tokens, index);
        } else {
            break;
        }
    }
    (lines, next)
}

/// The files `mod name;` could load from `file` inside the inline modules
/// `inline`: as if `file` were the root of its directory, and as if not.
fn module_files(file: &str, inline: &[&str], name: &str) -> Vec<String> {
    let (directory, base) = file.rsplit_once('/').unwrap_or(("", file));
    let stem = base.strip_suffix(".rs").unwrap_or(base);
    let mut candidates = Vec::new();
    for root in [vec![directory], vec![directory, stem]] {
        let mut parts: Vec<&str> = root.into_iter().filter(|part| !part.is_empty()).collect();
        parts.extend(inline);
        let prefix: String = parts.iter().map(|part| format!("{part}/")).collect();
        candidates.push(format!("{prefix}{name}.rs"));
        candidates.push(format!("{prefix}{name}/mod.rs"));
    }
    candidates
}

/// The name in `mod name;` if the item after the attributes and the
/// visibility at `at` is one.
fn module_declaration<'s>(tokens: &[Token<'s>], at: usize) -> Option<&'s str> {
    let mut at = after_attributes(tokens, at);
    if is_word(tokens.get(at), "pub") {
        at += 1;
        if is_punct(tokens.get(at), "(") {
            let close = tokens[at..]
                .iter()
                .position(|token| token.kind == Kind::Punct && token.text == ")")?;
            at += close + 1;
        }
    }
    let name = name_of(tokens.get(at + 1))?;
    (is_word(tokens.get(at), "mod") && is_punct(tokens.get(at + 2), ";")).then_some(name)
}

/// The runs of doc comments in one file, and which are read together.
fn scan<'s>(file: &'s str, tokens: &[Token<'s>]) -> FileDocs<'s> {
    let mut scanner = Scanner {
        file,
        docs: FileDocs::default(),
        frames: Vec::new(),
        pending: vec![None],
        block_start: true,
    };
    let mut index = 0;
    while let Some(token) = tokens.get(index) {
        if matches!(token.kind, Kind::OuterDoc | Kind::InnerDoc) {
            index = scanner.doc_run(tokens, index);
        } else if scanner.block_start
            && is_punct(tokens.get(index + 1), "!")
            && let Some(end) = attribute_end(tokens, index)
        {
            index = end;
        } else {
            scanner.block_start = false;
            scanner.delimiter(tokens, index);
            index += 1;
        }
    }
    scanner.docs
}

/// What [`scan`] knows between one token and the next.
struct Scanner<'s> {
    file: &'s str,
    docs: FileDocs<'s>,
    frames: Vec<Frame<'s>>,
    /// For the depth of each open delimiter and the file's, the run of
    /// `///` to read with the next `{` block opened there.
    pending: Vec<Option<usize>>,
    /// Whether nothing but inner attributes stands since the last `{`, or
    /// since the start of the file.
    block_start: bool,
}

impl<'s> Scanner<'s> {
    /// Records the run of doc comments that starts at `index`, and gives
    /// the index after it.
    fn doc_run(&mut self, tokens: &[Token<'s>], index: usize) -> usize {
        let kind = tokens[index].kind;
        let (lines, next) = collect(self.file, tokens, index, kind);
        let run = self.docs.runs.len();
        self.docs.runs.push(lines);
        if kind == Kind::OuterDoc {
            self.set_pending(Some(run));
            if let Some(name) = module_declaration(tokens, next) {
                let inline: Vec<&str> = self
                    .frames
                    .iter()
                    .filter_map(|frame| frame.module)
                    .collect();
                self.docs
                    .modules
                    .push((run, module_files(self.file, &inline, name)));
            }
        } else if self.block_start {
            match self.frames.last() {
                None => self.docs.leading = Some(run),
                Some(frame) => self
                    .docs
                    .together
                    .extend(frame.opener.map(|outer| (outer, run))),
            }
        }
        self.block_start = false;
        next
    }

    fn set_pending(&mut self, run: Option<usize>) {
        if let Some(slot) = self.pending.last_mut() {
            *slot = run;
        }
    }

    /// Opens or closes the delimiter at `index`, or ends an item at a `;`.
    fn delimiter(&mut self, tokens: &[Token<'s>], index: usize) {
        let token = tokens[index];
        if token.kind != Kind::Punct {
            return;
        }
        match token.text {
            "{" | "(" | "[" => {
                let brace = token.text == "{";
                let opener = if brace {
                    self.pending.last().copied().flatten()
                } else {
                    None
                };
                let after_mod = is_word(index.checked_sub(2).and_then(|at| tokens.get(at)), "mod");
                let module = if brace && after_mod {
                    name_of(tokens.get(index - 1))
                } else {
                    None
                };
                self.frames.push(Frame { opener, module });
                self.pending.push(None);
                self.block_start = brace;
            }
            "}" | ")" | "]" if !self.frames.is_empty() => {
                self.frames.pop();
                self.pending.pop();
            }
            ";" => self.set_pending(None),
            _ => {}
        }
    }
}

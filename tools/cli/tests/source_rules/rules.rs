//! Items 1 to 4 of ADR-0011's check and the start of `main`, each a
//! function from the repository to what it refuses.

use super::Finding;
use super::docs::compiled_blocks_in;
use super::lexer::{Kind, Token, is_shebang, lex};
use super::manifest::{self, Role, Table, Value};
use super::pinned::{
    BINARY, BINARY_PATH, CALL, COMMAND_MANIFEST, EXCEPTION, EXCEPTION_MANIFEST, MAIN, PINNED,
    PINNED_MANIFEST,
};
use super::repository::Repository;
use std::collections::BTreeMap;

/// The identifiers that occur nowhere (item 2).
const LISTED: [&str; 6] = [
    "asm",
    "naked_asm",
    "include",
    "macro_export",
    "no_mangle",
    "export_name",
];

/// How often the exception holds the keyword `unsafe` and the identifiers
/// `unsafe_code`, `link_section` and `global_asm` (item 2). The last is an
/// unsafe item that the keyword does not count (ADR-0017 U1).
const IN_THE_EXCEPTION: [(&str, usize); 4] = [
    ("unsafe", 9),
    ("unsafe_code", 1),
    ("link_section", 1),
    ("global_asm", 1),
];

/// The identifiers that occur in no attribute (items 2 and 4).
const NOT_IN_ATTRIBUTES: [&str; 2] = ["path", "doc"];

/// Each source's tokens, comments and literals set aside, with its path.
/// A CR before a LF is whitespace to the lexer, so these rules, which read
/// identifiers, punctuation and block doc comments, need no other reading
/// of line ends.
fn each_source(repository: &Repository, mut visit: impl FnMut(&str, &[Token<'_>])) {
    for (path, text) in &repository.sources {
        visit(path, &lex(text));
    }
}

fn is_identifier(token: &Token<'_>, name: &str) -> bool {
    matches!(token.kind, Kind::Ident { .. }) && token.text == name
}

/// Item 1: the exception and its manifest are the pinned texts, byte for
/// byte, so that the manifest names no other file for Cargo to compile.
pub fn exception_is_pinned(repository: &Repository) -> Vec<Finding> {
    let mut findings = Vec::new();
    let pins = [
        (EXCEPTION, repository.sources.get(EXCEPTION), PINNED),
        (
            EXCEPTION_MANIFEST,
            repository.manifests.get(EXCEPTION_MANIFEST),
            PINNED_MANIFEST,
        ),
    ];
    for (path, text, pinned) in pins {
        match text {
            Some(text) if text == pinned => {}
            Some(_) => findings.push(Finding::new(
                path,
                "item 1: not the pinned text, byte for byte",
            )),
            None => findings.push(Finding::new(path, "item 1: the file is missing")),
        }
    }
    findings
}

/// Item 2: every source is read as rustc reads it. None begins with a
/// byte-order mark, which rustc takes off, or with a first line that rustc
/// takes as a shebang and does not compile (the reviewer of `6be7420`'s
/// R61-2): the rules would read that line, and what it opens, as rustc does
/// not.
pub fn read_as_rustc_reads_it(repository: &Repository) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (path, text) in &repository.sources {
        if text.starts_with('\u{feff}') {
            findings.push(Finding::at(
                path,
                1,
                "item 2: a byte-order mark, which rustc takes off",
            ));
        }
        if is_shebang(text) {
            findings.push(Finding::at(
                path,
                1,
                "item 2: a first line that rustc takes as a shebang and does not compile",
            ));
        }
    }
    findings
}

/// Item 2: `unsafe`, `unsafe_code`, `link_section` and `global_asm` occur
/// only in the exception, and there only as often as in the pinned text.
pub fn unsafe_only_in_the_exception(repository: &Repository) -> Vec<Finding> {
    let mut findings = Vec::new();
    each_source(repository, |path, tokens| {
        for (name, allowed) in IN_THE_EXCEPTION {
            let allowed = if path == EXCEPTION { allowed } else { 0 };
            let found: Vec<&Token<'_>> = tokens
                .iter()
                .filter(|token| is_identifier(token, name))
                .collect();
            if found.len() > allowed {
                findings.extend(found.iter().map(|token| {
                    let what = format!(
                        "item 2: `{name}`, {} time(s) here, {allowed} allowed",
                        found.len()
                    );
                    Finding::at(path, token.line, what)
                }));
            }
        }
    });
    findings
}

/// Item 2: `asm`, `naked_asm`, `include`, `macro_export`, `no_mangle` and
/// `export_name` occur nowhere, in any position.
pub fn no_listed_identifier(repository: &Repository) -> Vec<Finding> {
    let mut findings = Vec::new();
    each_source(repository, |path, tokens| {
        for token in tokens {
            if LISTED.iter().any(|name| is_identifier(token, name)) {
                findings.push(Finding::at(
                    path,
                    token.line,
                    format!("item 2: `{}`", token.text),
                ));
            }
        }
    });
    findings
}

/// Whether each token is inside an attribute, `#[...]` or `#![...]`,
/// brackets included, in one pass. An attribute runs to the bracket that
/// closes its own, so an attribute inside it is inside it; one that does
/// not end runs to the end of the file.
fn in_attributes(tokens: &[Token<'_>]) -> Vec<bool> {
    let punct = |at: usize, text: &str| {
        tokens
            .get(at)
            .is_some_and(|token| token.kind == Kind::Punct && token.text == text)
    };
    let mut inside = vec![false; tokens.len()];
    let mut depth = 0_usize;
    let mut at = 0;
    while at < tokens.len() {
        if depth == 0 {
            let open = if punct(at + 1, "!") { at + 2 } else { at + 1 };
            if !punct(at, "#") || !punct(open, "[") {
                at += 1;
                continue;
            }
            inside[at..open].fill(true);
            at = open;
        }
        inside[at] = true;
        if punct(at, "[") {
            depth += 1;
        } else if punct(at, "]") {
            depth -= 1;
        }
        at += 1;
    }
    inside
}

/// What in an attribute items 2 and 4 refuse, if `token` is that.
fn refused_in_an_attribute(token: &Token<'_>) -> Option<String> {
    if NOT_IN_ATTRIBUTES
        .iter()
        .any(|name| is_identifier(token, name))
    {
        return Some(format!("items 2 and 4: `{}` in an attribute", token.text));
    }
    let metavariable = token.kind == Kind::Punct && token.text == "$";
    metavariable.then(|| "items 2 and 4: a macro's metavariable in an attribute, which may stand for `path` or `doc`".to_owned())
}

/// Items 2 and 4: `path` and `doc` occur in no attribute, comments and
/// literals set aside. An attribute that holds a macro's metavariable, as in
/// `#[$name = "..."]` or `$(#[$meta])*`, is refused too: once the macro is
/// expanded, the metavariable may be either word.
pub fn no_path_or_doc_attribute(repository: &Repository) -> Vec<Finding> {
    let mut findings = Vec::new();
    each_source(repository, |path, tokens| {
        for (token, inside) in tokens.iter().zip(in_attributes(tokens)) {
            if let Some(what) = refused_in_an_attribute(token).filter(|_| inside) {
                findings.push(Finding::at(path, token.line, what));
            }
        }
    });
    findings
}

/// The manifests, read, and a finding for each that cannot be.
fn parsed_manifests(
    repository: &Repository,
    findings: &mut Vec<Finding>,
) -> BTreeMap<String, Table> {
    let mut parsed = BTreeMap::new();
    for (path, text) in &repository.manifests {
        match manifest::parse(text) {
            Ok(table) => {
                parsed.insert(path.clone(), table);
            }
            Err(error) => findings.push(Finding::new(
                path,
                format!("item 3: not read as TOML: {error}"),
            )),
        }
    }
    parsed
}

/// Item 3: the manifests take the workspace's lints, the exception's is
/// the workspace's with `deny`, the root forbids; no build script, no
/// proc-macro crate, no Cargo configuration.
pub fn manifests_and_configuration(repository: &Repository) -> Vec<Finding> {
    let mut findings = Vec::new();
    let manifests = parsed_manifests(repository, &mut findings);
    let empty = Table::new();
    let root = manifests.get("Cargo.toml").unwrap_or(&empty);
    for required in ["Cargo.toml", EXCEPTION_MANIFEST] {
        if !repository.manifests.contains_key(required) {
            findings.push(Finding::new(required, "item 3: the manifest is missing"));
        }
    }
    for (path, table) in &manifests {
        let role = match path.as_str() {
            "Cargo.toml" => Role::Root,
            EXCEPTION_MANIFEST => Role::Exception,
            _ => Role::Other,
        };
        findings.extend(
            manifest::check(table, role, root)
                .into_iter()
                .map(|what| Finding::new(path, what)),
        );
        let directory = path.rsplit_once('/').map_or("", |(directory, _)| directory);
        for (place, named) in manifest::named_packages(table) {
            let read = match named {
                Value::Text(named) => manifest::manifest_named(directory, named)
                    .is_some_and(|named| repository.manifests.contains_key(&named)),
                _ => false,
            };
            if !read {
                findings.push(Finding::new(
                    path,
                    format!(
                        "item 3: `{place}` is {named:?}, which leads to no manifest the test reads"
                    ),
                ));
            }
        }
        if table.contains_key("package") {
            let build = match path.rsplit_once('/') {
                Some((directory, _)) => format!("{directory}/build.rs"),
                None => "build.rs".to_owned(),
            };
            if repository.paths.contains(&build) {
                findings.push(Finding::new(
                    build,
                    "item 3: a build script at a package's root",
                ));
            }
        }
    }
    for path in &repository.paths {
        let name = path
            .rsplit_once('/')
            .map_or(path.as_str(), |(_, name)| name);
        if path == ".cargo/config"
            || path == ".cargo/config.toml"
            || path.ends_with("/.cargo/config")
            || path.ends_with("/.cargo/config.toml")
        {
            findings.push(Finding::new(path, "item 3: a Cargo configuration"));
        }
        if matches!(name, "rust-toolchain" | "rust-toolchain.toml") {
            findings.push(Finding::new(
                path,
                "item 3: a toolchain file, which rustup reads before the toolchain the checks \
                 are run with",
            ));
        }
        if !path.contains('/') && path.ends_with(".rs") {
            findings.push(Finding::new(
                path,
                "item 3: a Rust source directly in the repository's root, whose `mod` \
                 declarations may reach the root's `target/`, which the test does not read",
            ));
        }
    }
    findings
}

/// Item 4: no block doc comment, and no documentation that opens a code
/// block rustdoc would compile.
pub fn no_compiled_doc_block(repository: &Repository) -> Vec<Finding> {
    let mut findings = Vec::new();
    each_source(repository, |path, tokens| {
        for token in tokens.iter().filter(|token| token.kind == Kind::BlockDoc) {
            findings.push(Finding::at(path, token.line, "item 4: a block doc comment"));
        }
    });
    findings.extend(compiled_blocks_in(&repository.sources));
    findings
}

/// Whether [`COMMAND_MANIFEST`] makes [`MAIN`] the binary [`BINARY`].
fn binary_is_main(repository: &Repository) -> Option<Finding> {
    let parsed = repository
        .manifests
        .get(COMMAND_MANIFEST)
        .map(|text| manifest::parse(text));
    let Some(Ok(table)) = parsed else {
        return Some(Finding::new(
            COMMAND_MANIFEST,
            "main: the manifest is missing or not TOML",
        ));
    };
    let name = Value::Text(BINARY.to_owned());
    let path = Value::Text(BINARY_PATH.to_owned());
    let binaries: Vec<&Table> = match table.get("bin") {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| match item {
                Value::Table(binary) if binary.get("name") == Some(&name) => Some(binary),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    match binaries.as_slice() {
        [binary] if binary.get("path") == Some(&path) => None,
        _ => Some(Finding::new(
            COMMAND_MANIFEST,
            format!("main: not one `[[bin]]` named `{BINARY}` at `{BINARY_PATH}`"),
        )),
    }
}

/// The names the call is made of, with `main`. In [`MAIN`] each occurs
/// once, so that `main` is not made twice, by a macro or under `cfg`, and
/// the call's path cannot reach an item of the same name. Elsewhere only the
/// exception names the last two.
const CALL_NAMES: [&str; 3] = ["main", "vertex_xfsz", "ignore_file_size_signal"];

/// The names of the call wherever else they occur.
fn call_names_elsewhere(repository: &Repository) -> Vec<Finding> {
    let mut findings = Vec::new();
    each_source(repository, |path, tokens| {
        if path == MAIN || path == EXCEPTION {
            return;
        }
        for token in tokens {
            if CALL_NAMES[1..]
                .iter()
                .any(|name| is_identifier(token, name))
            {
                let what = format!("main: `{}` outside `main.rs` and the exception", token.text);
                findings.push(Finding::at(path, token.line, what));
            }
        }
    });
    findings
}

/// `main` of the command begins with the call of the exception: the
/// manifest makes [`MAIN`] the binary; `main`, `vertex_xfsz` and
/// `ignore_file_size_signal` occur once each there, and the last two in no
/// other source but the exception; and the first statement of `main`'s
/// body, comments set aside, is the call.
pub fn main_begins_with_the_call(repository: &Repository) -> Vec<Finding> {
    let mut findings: Vec<Finding> = binary_is_main(repository).into_iter().collect();
    findings.extend(call_names_elsewhere(repository));
    let Some(text) = repository.sources.get(MAIN) else {
        findings.push(Finding::new(MAIN, "main: the source is missing"));
        return findings;
    };
    let tokens = lex(text);
    for name in CALL_NAMES {
        let count = tokens
            .iter()
            .filter(|token| is_identifier(token, name))
            .count();
        if count != 1 {
            let what = format!("main: the identifier `{name}` {count} time(s), not once");
            findings.push(Finding::new(MAIN, what));
        }
    }
    let Some(at) = tokens
        .windows(2)
        .position(|pair| is_identifier(&pair[0], "fn") && is_identifier(&pair[1], "main"))
    else {
        findings.push(Finding::new(MAIN, "main: no `fn main`"));
        return findings;
    };
    let first: Vec<&str> = tokens[at..]
        .iter()
        .position(|token| token.kind == Kind::Punct && token.text == "{")
        .map(|offset| {
            let start = at + offset + 1;
            tokens[start..]
                .iter()
                .take(CALL.len())
                .map(|token| token.text)
                .collect()
        })
        .unwrap_or_default();
    if first != CALL {
        let what = format!("main: does not begin with `{}`", CALL.concat());
        findings.push(Finding::at(MAIN, tokens[at].line, what));
    }
    findings
}

//! A reader of Cargo manifests, as far as item 3 of ADR-0011's check needs
//! one, and item 3's rules for one manifest.
//!
//! It reads TOML 1.0: tables, arrays of tables, dotted and quoted keys,
//! the four kinds of string with their escapes, arrays, inline tables and
//! booleans. Numbers and dates are kept as their text. What TOML 1.0 does
//! not allow, it refuses, so that a manifest Cargo might read in a way this
//! does not is a finding rather than a pass. A value nested deeper than
//! [`DEEPEST`] is refused too, every key of a table header or a dotted key
//! counting as one level and every array as one, so that no manifest can
//! exhaust the stack in reading or in dropping what was read.

use std::collections::{BTreeMap, BTreeSet};

/// The deepest a value is read: the number of keys above it, its table
/// header's and its own dotted key's, inside an inline table too, and of
/// arrays around it. `a = 1` is at depth 1; an array of tables counts as its
/// key.
const DEEPEST: usize = 128;

/// A TOML value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// A string of any of the four kinds, its escapes read.
    Text(String),
    /// `true` or `false`.
    Boolean(bool),
    /// A number or a date, as written.
    Other(String),
    /// An array, or an array of tables.
    Array(Vec<Value>),
    /// A table, inline or not.
    Table(Table),
}

/// A TOML table: its keys, read, and their values.
pub type Table = BTreeMap<String, Value>;

/// Which of item 3's rules a manifest is held to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The root's: it forbids `unsafe_code` for the workspace.
    Root,
    /// The exception's: its lint table is the workspace's with
    /// `unsafe_code = "deny"`.
    Exception,
    /// Any other: `[lints] workspace = true`.
    Other,
}

/// `text` read as TOML, or why it is not.
pub fn parse(text: &str) -> Result<Table, String> {
    let mut parser = Parser {
        chars: text.chars().collect(),
        at: 0,
    };
    parser
        .document()
        .map_err(|error| format!("line {}: {error}", parser.line()))
}

/// What item 3 refuses in `manifest`, a manifest of `role`, in the
/// workspace whose root manifest is `root`.
pub fn check(manifest: &Table, role: Role, root: &Table) -> Vec<String> {
    let mut findings = Vec::new();
    match role {
        Role::Root => {
            root_forbids(manifest, &mut findings);
            if manifest.contains_key("package") {
                takes_workspace_lints(manifest, &mut findings);
            }
        }
        Role::Exception => exception_lints(manifest, root, &mut findings),
        Role::Other => takes_workspace_lints(manifest, &mut findings),
    }
    if manifest.contains_key("project") {
        findings.push(
            "item 3: a `[project]` table, which Cargo 1.100.1 reads as `[package]`".to_owned(),
        );
    }
    no_build_script(manifest, &mut findings);
    no_proc_macro(manifest, &mut findings);
    target_paths(manifest, role, &mut findings);
    findings
}

fn get<'t>(table: &'t Table, keys: &[&str]) -> Option<&'t Value> {
    let (last, parents) = keys.split_last()?;
    let mut current = table;
    for key in parents {
        let Value::Table(inner) = current.get(*key)? else {
            return None;
        };
        current = inner;
    }
    current.get(*last)
}

fn takes_workspace_lints(manifest: &Table, findings: &mut Vec<String>) {
    let wanted = Value::Table(Table::from([(
        "workspace".to_owned(),
        Value::Boolean(true),
    )]));
    if manifest.get("lints") != Some(&wanted) {
        findings.push(format!(
            "item 3: the lint table is {:?}, not `[lints] workspace = true` alone",
            manifest.get("lints")
        ));
    }
}

fn exception_lints(manifest: &Table, root: &Table, findings: &mut Vec<String>) {
    let Some(Value::Table(workspace)) = get(root, &["workspace", "lints"]) else {
        findings.push("item 3: the root manifest has no `[workspace.lints]`".to_owned());
        return;
    };
    let mut wanted = workspace.clone();
    if let Some(Value::Table(rust)) = wanted.get_mut("rust") {
        rust.insert("unsafe_code".to_owned(), Value::Text("deny".to_owned()));
    }
    if manifest.get("lints") != Some(&Value::Table(wanted)) {
        findings.push(
            "item 3: the exception's lint table is not the workspace's with `unsafe_code = \"deny\"`"
                .to_owned(),
        );
    }
}

/// Whether `value` is the level `level`, alone or as `{ level = ... }`.
fn is_level(value: &Value, level: &str) -> bool {
    match value {
        Value::Text(text) => text == level,
        Value::Table(table) => table.get("level") == Some(&Value::Text(level.to_owned())),
        _ => false,
    }
}

fn root_forbids(manifest: &Table, findings: &mut Vec<String>) {
    let rust = match get(manifest, &["workspace", "lints", "rust"]) {
        Some(Value::Table(rust)) => rust.clone(),
        _ => Table::new(),
    };
    let forbids = rust
        .get("unsafe_code")
        .is_some_and(|value| is_level(value, "forbid"));
    // Cargo reads `unsafe-code` as the same lint, the one other key that
    // names it.
    if !forbids || rust.contains_key("unsafe-code") {
        findings.push(
            "item 3: the root does not forbid `unsafe_code` in `[workspace.lints.rust]`, and only that"
                .to_owned(),
        );
    }
}

fn no_build_script(manifest: &Table, findings: &mut Vec<String>) {
    if let Some(build) = get(manifest, &["package", "build"])
        && *build != Value::Boolean(false)
    {
        findings.push(format!("item 3: a build script, `build = {build:?}`"));
    }
}

/// Every target table: `[lib]`, and each of `[[bin]]`, `[[example]]`,
/// `[[test]]` and `[[bench]]`.
fn targets(manifest: &Table) -> Vec<&Table> {
    let mut found = Vec::new();
    if let Some(Value::Table(lib)) = manifest.get("lib") {
        found.push(lib);
    }
    for kind in ["bin", "example", "test", "bench"] {
        if let Some(Value::Array(items)) = manifest.get(kind) {
            found.extend(items.iter().filter_map(|item| match item {
                Value::Table(table) => Some(table),
                _ => None,
            }));
        }
    }
    found
}

/// The tables of dependencies Cargo reads, in either spelling.
const DEPENDENCIES: [&str; 5] = [
    "dependencies",
    "dev-dependencies",
    "dev_dependencies",
    "build-dependencies",
    "build_dependencies",
];

/// Each entry of `table` that gives a `path`, as where it is and the path.
fn paths_of<'t>(table: &'t Table, place: &str, named: &mut Vec<(String, &'t Value)>) {
    for (name, entry) in table {
        if let Value::Table(entry) = entry
            && let Some(path) = entry.get("path")
        {
            named.push((format!("{place}.{name}"), path));
        }
    }
}

/// Every path by which `manifest` names a package's directory for Cargo to
/// load: a dependency's, in every table of dependencies, `[target]`'s and
/// `[workspace.dependencies]` included; a `[patch]` or `[replace]` entry's;
/// each workspace member and default member; and `package.workspace`. Each
/// is where it is and the value given (the implementing step's survey of
/// round four, m14 to m23 and m38).
pub fn named_packages(manifest: &Table) -> Vec<(String, &Value)> {
    let mut named = Vec::new();
    let mut tables: Vec<(String, &Table)> = Vec::new();
    for kind in DEPENDENCIES {
        if let Some(Value::Table(table)) = manifest.get(kind) {
            tables.push((kind.to_owned(), table));
        }
    }
    if let Some(Value::Table(targets)) = manifest.get("target") {
        for (platform, target) in targets {
            for kind in DEPENDENCIES {
                if let Value::Table(target) = target
                    && let Some(Value::Table(table)) = target.get(kind)
                {
                    tables.push((format!("target.{platform}.{kind}"), table));
                }
            }
        }
    }
    if let Some(Value::Table(table)) = get(manifest, &["workspace", "dependencies"]) {
        tables.push(("workspace.dependencies".to_owned(), table));
    }
    if let Some(Value::Table(patches)) = manifest.get("patch") {
        for (source, table) in patches {
            if let Value::Table(table) = table {
                tables.push((format!("patch.{source}"), table));
            }
        }
    }
    if let Some(Value::Table(table)) = manifest.get("replace") {
        tables.push(("replace".to_owned(), table));
    }
    for (place, table) in tables {
        paths_of(table, &place, &mut named);
    }
    for key in ["members", "default-members"] {
        match get(manifest, &["workspace", key]) {
            Some(Value::Array(items)) => {
                named.extend(items.iter().map(|item| (format!("workspace.{key}"), item)));
            }
            Some(other) => named.push((format!("workspace.{key}"), other)),
            None => {}
        }
    }
    if let Some(path) = get(manifest, &["package", "workspace"]) {
        named.push(("package.workspace".to_owned(), path));
    }
    named
}

/// The manifest that `path`, named by the manifest in `directory`, leads
/// to, read lexically as Cargo reads a path dependency's: `None` for a path
/// that begins at the root, holds a glob's `*`, `?` or `[`, or climbs out of
/// the repository with `..`.
pub fn manifest_named(directory: &str, path: &str) -> Option<String> {
    if path.starts_with('/') || path.contains(['*', '?', '[']) {
        return None;
    }
    let mut parts: Vec<&str> = directory
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    parts.push("Cargo.toml");
    Some(parts.join("/"))
}

/// Whether `path`, a target's `path`, is a relative `.rs` file below the
/// manifest's directory: no `..`, no root, and no directory named `target`
/// or `.git` on the way.
fn is_rust_source_below(path: &str) -> bool {
    path.ends_with(".rs")
        && !path.starts_with('/')
        && path
            .split('/')
            .all(|part| !matches!(part, ".." | "target" | ".git"))
}

/// Whether `path` names a file in the manifest's own directory, with no
/// directory before it but `.`.
fn is_in_the_manifests_directory(path: &str) -> bool {
    path.split('/')
        .filter(|part| !matches!(*part, "" | "."))
        .count()
        == 1
}

/// Every target's `path` names a Rust source below the manifest, which the
/// rules read (the reviewer of `6be7420`'s R61-1). In the root's manifest it
/// names none directly in the root, where no Rust source may lie (the
/// reviewer of `a156f5c`'s R61-7).
fn target_paths(manifest: &Table, role: Role, findings: &mut Vec<String>) {
    for target in targets(manifest) {
        match target.get("path") {
            None => {}
            Some(Value::Text(path))
                if role == Role::Root && is_in_the_manifests_directory(path) =>
            {
                findings.push(format!(
                    "item 3: a target's `path`, {path:?}, that names a file directly in the \
                     repository's root, where no Rust source may lie"
                ));
            }
            Some(Value::Text(path)) if is_rust_source_below(path) => {}
            Some(path) => findings.push(format!(
                "item 3: a target's `path`, {path:?}, that is not a relative `.rs` file below \
                 the manifest, outside `target` and `.git`"
            )),
        }
    }
}

fn no_proc_macro(manifest: &Table, findings: &mut Vec<String>) {
    let proc_macro = Value::Text("proc-macro".to_owned());
    for target in targets(manifest) {
        let flagged = ["proc-macro", "proc_macro"].iter().any(|key| {
            target
                .get(*key)
                .is_some_and(|value| *value != Value::Boolean(false))
        });
        let typed = ["crate-type", "crate_type"].iter().any(|key| {
            matches!(target.get(*key), Some(Value::Array(types)) if types.contains(&proc_macro))
        });
        if flagged || typed {
            findings.push(format!("item 3: a proc-macro crate, {target:?}"));
        }
    }
}

/// Why a value too deep is refused.
fn deeper() -> String {
    format!("keys and arrays nested deeper than {DEEPEST}")
}

struct Parser {
    chars: Vec<char>,
    at: usize,
}

type Read<T> = Result<T, String>;

impl Parser {
    fn line(&self) -> usize {
        1 + self.chars[..self.at.min(self.chars.len())]
            .iter()
            .filter(|c| **c == '\n')
            .count()
    }

    fn peek(&self, n: usize) -> Option<char> {
        self.chars.get(self.at + n).copied()
    }

    fn starts(&self, text: &str) -> bool {
        text.chars()
            .enumerate()
            .all(|(n, c)| self.peek(n) == Some(c))
    }

    fn expect(&mut self, c: char) -> Read<()> {
        if self.peek(0) == Some(c) {
            self.at += 1;
            Ok(())
        } else {
            Err(format!("`{c}` expected, {:?} found", self.peek(0)))
        }
    }

    fn spaces(&mut self) {
        while matches!(self.peek(0), Some(' ' | '\t')) {
            self.at += 1;
        }
    }

    fn comment(&mut self) {
        if self.peek(0) == Some('#') {
            while !matches!(self.peek(0), None | Some('\n')) {
                self.at += 1;
            }
        }
    }

    /// Whether a newline is next, and if so, moves past it.
    fn newline(&mut self) -> bool {
        if self.starts("\r\n") {
            self.at += 2;
            true
        } else if self.peek(0) == Some('\n') {
            self.at += 1;
            true
        } else {
            false
        }
    }

    /// Spaces, comments and newlines, as between the values of an array.
    fn blank(&mut self) {
        loop {
            self.spaces();
            self.comment();
            if !self.newline() {
                return;
            }
        }
    }

    /// The end of a line: spaces, a comment, a newline or the end.
    fn line_end(&mut self) -> Read<()> {
        self.spaces();
        self.comment();
        if self.newline() || self.peek(0).is_none() {
            Ok(())
        } else {
            Err(format!(
                "the end of the line expected, {:?} found",
                self.peek(0)
            ))
        }
    }

    fn document(&mut self) -> Read<Table> {
        let mut root = Table::new();
        let mut current: Vec<String> = Vec::new();
        let mut headers = BTreeSet::new();
        loop {
            self.blank();
            if self.peek(0).is_none() {
                return Ok(root);
            }
            if self.starts("[[") {
                self.at += 2;
                current = self.dotted_key(0)?;
                self.expect(']')?;
                self.expect(']')?;
                append_table(&mut root, &current)?;
            } else if self.peek(0) == Some('[') {
                self.at += 1;
                current = self.dotted_key(0)?;
                self.expect(']')?;
                if !headers.insert(current.clone()) {
                    return Err(format!("the table {current:?} defined twice"));
                }
                table_at(&mut root, &current)?;
            } else {
                let keys = self.dotted_key(current.len())?;
                self.expect('=')?;
                let value = self.value(current.len() + keys.len())?;
                insert(table_at(&mut root, &current)?, &keys, value)?;
            }
            self.line_end()?;
        }
    }

    /// A key and its dots, spaces around them included, under `above` keys
    /// and arrays.
    fn dotted_key(&mut self, above: usize) -> Read<Vec<String>> {
        let mut keys = Vec::new();
        loop {
            self.spaces();
            keys.push(self.key()?);
            if above + keys.len() > DEEPEST {
                return Err(deeper());
            }
            self.spaces();
            if self.peek(0) != Some('.') {
                return Ok(keys);
            }
            self.at += 1;
        }
    }

    fn key(&mut self) -> Read<String> {
        match self.peek(0) {
            Some('"') => self.basic_string(),
            Some('\'') => self.literal_string(),
            _ => {
                let start = self.at;
                while self
                    .peek(0)
                    .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                {
                    self.at += 1;
                }
                if start == self.at {
                    return Err(format!("a key expected, {:?} found", self.peek(0)));
                }
                Ok(self.chars[start..self.at].iter().collect())
            }
        }
    }

    /// A value at `depth`, as [`DEEPEST`] counts it.
    fn value(&mut self, depth: usize) -> Read<Value> {
        if depth > DEEPEST {
            return Err(deeper());
        }
        self.spaces();
        match self.peek(0) {
            Some('"') if self.starts("\"\"\"") => self.multiline_basic_string().map(Value::Text),
            Some('"') => self.basic_string().map(Value::Text),
            Some('\'') if self.starts("'''") => self.multiline_literal_string().map(Value::Text),
            Some('\'') => self.literal_string().map(Value::Text),
            Some('[') => self.array(depth),
            Some('{') => self.inline_table(depth),
            _ => self.scalar(),
        }
    }

    fn scalar(&mut self) -> Read<Value> {
        let start = self.at;
        while self
            .peek(0)
            .is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+' | '.' | ':'))
        {
            self.at += 1;
        }
        let text: String = self.chars[start..self.at].iter().collect();
        match text.as_str() {
            "" => Err(format!("a value expected, {:?} found", self.peek(0))),
            "true" => Ok(Value::Boolean(true)),
            "false" => Ok(Value::Boolean(false)),
            _ => Ok(Value::Other(text)),
        }
    }

    fn array(&mut self, depth: usize) -> Read<Value> {
        self.expect('[')?;
        let mut items = Vec::new();
        loop {
            self.blank();
            if self.peek(0) == Some(']') {
                self.at += 1;
                return Ok(Value::Array(items));
            }
            items.push(self.value(depth + 1)?);
            self.blank();
            match self.peek(0) {
                Some(',') => self.at += 1,
                Some(']') => {}
                other => return Err(format!("`,` or `]` expected, {other:?} found")),
            }
        }
    }

    fn inline_table(&mut self, depth: usize) -> Read<Value> {
        self.expect('{')?;
        let mut table = Table::new();
        self.spaces();
        if self.peek(0) == Some('}') {
            self.at += 1;
            return Ok(Value::Table(table));
        }
        loop {
            let keys = self.dotted_key(depth)?;
            self.expect('=')?;
            let value = self.value(depth + keys.len())?;
            insert(&mut table, &keys, value)?;
            self.spaces();
            match self.peek(0) {
                Some(',') => self.at += 1,
                Some('}') => {
                    self.at += 1;
                    return Ok(Value::Table(table));
                }
                other => return Err(format!("`,` or `}}` expected, {other:?} found")),
            }
        }
    }

    /// One character of a basic string's body, an escape read, or `None` at
    /// its closing quote.
    fn basic_char(&mut self) -> Read<Option<char>> {
        match self.peek(0) {
            None => Err("a string that does not end".to_owned()),
            Some('\\') => {
                self.at += 1;
                self.escape().map(Some)
            }
            Some(c) => {
                self.at += 1;
                Ok(Some(c))
            }
        }
    }

    fn escape(&mut self) -> Read<char> {
        let c = self.peek(0).ok_or("an escape that does not end")?;
        self.at += 1;
        let digits = match c {
            'b' => return Ok('\u{8}'),
            't' => return Ok('\t'),
            'n' => return Ok('\n'),
            'f' => return Ok('\u{c}'),
            'r' => return Ok('\r'),
            '"' => return Ok('"'),
            '\\' => return Ok('\\'),
            'u' => 4,
            'U' => 8,
            other => return Err(format!("the escape `\\{other}`")),
        };
        // Fewer digits are left only at the end of the text, where the
        // string does not end, which is refused.
        let hex: String = self
            .chars
            .get(self.at..)
            .unwrap_or_default()
            .iter()
            .take(digits)
            .collect();
        self.at += hex.chars().count();
        u32::from_str_radix(&hex, 16)
            .ok()
            .filter(|_| hex.chars().all(|c| c.is_ascii_hexdigit()))
            .and_then(char::from_u32)
            .ok_or_else(|| format!("the escape `\\{c}{hex}`"))
    }

    fn basic_string(&mut self) -> Read<String> {
        self.expect('"')?;
        let mut text = String::new();
        loop {
            if matches!(self.peek(0), Some('"')) {
                self.at += 1;
                return Ok(text);
            }
            if matches!(self.peek(0), Some('\n' | '\r')) {
                return Err("a newline in a string".to_owned());
            }
            if let Some(c) = self.basic_char()? {
                text.push(c);
            }
        }
    }

    fn literal_string(&mut self) -> Read<String> {
        self.expect('\'')?;
        let start = self.at;
        loop {
            match self.peek(0) {
                None | Some('\n' | '\r') => {
                    return Err("a literal string that does not end".to_owned());
                }
                Some('\'') => break,
                Some(_) => self.at += 1,
            }
        }
        let text = self.chars[start..self.at].iter().collect();
        self.at += 1;
        Ok(text)
    }

    /// Whether the closing `quote`s of a multi-line string are next; if so,
    /// moves past them and pushes the one or two quotes before them.
    fn closes(&mut self, quote: char, text: &mut String) -> Read<bool> {
        let run = (0..).take_while(|n| self.peek(*n) == Some(quote)).count();
        if run < 3 {
            return Ok(false);
        }
        if run > 5 {
            return Err(format!("{run} quotes in a row"));
        }
        text.extend(std::iter::repeat_n(quote, run - 3));
        self.at += run;
        Ok(true)
    }

    fn multiline_basic_string(&mut self) -> Read<String> {
        self.at += 3;
        self.newline();
        let mut text = String::new();
        loop {
            if self.closes('"', &mut text)? {
                return Ok(text);
            }
            if self.peek(0) == Some('\\') && self.line_ending_backslash() {
                continue;
            }
            if self.newline() {
                text.push('\n');
            } else if let Some(c) = self.basic_char()? {
                text.push(c);
            }
        }
    }

    /// A backslash, spaces and a newline, with the spaces and newlines after
    /// them: none of it is in the string.
    fn line_ending_backslash(&mut self) -> bool {
        let mut n = 1;
        while matches!(self.peek(n), Some(' ' | '\t')) {
            n += 1;
        }
        if !matches!(self.peek(n), Some('\n' | '\r')) {
            return false;
        }
        self.at += n;
        while matches!(self.peek(0), Some(' ' | '\t' | '\n' | '\r')) {
            self.at += 1;
        }
        true
    }

    fn multiline_literal_string(&mut self) -> Read<String> {
        self.at += 3;
        self.newline();
        let mut text = String::new();
        loop {
            if self.closes('\'', &mut text)? {
                return Ok(text);
            }
            if self.newline() {
                text.push('\n');
                continue;
            }
            let c = self.peek(0).ok_or("a literal string that does not end")?;
            text.push(c);
            self.at += 1;
        }
    }
}

/// The table at `path` from `root`, made where it is not, through the last
/// table of an array of tables.
fn table_at<'t>(root: &'t mut Table, path: &[String]) -> Read<&'t mut Table> {
    let mut current = root;
    for key in path {
        let value = current
            .entry(key.clone())
            .or_insert_with(|| Value::Table(Table::new()));
        current = match value {
            Value::Table(table) => table,
            Value::Array(items) => match items.last_mut() {
                Some(Value::Table(table)) => table,
                _ => return Err(format!("`{key}` is an array, not of tables")),
            },
            _ => return Err(format!("`{key}` is not a table")),
        };
    }
    Ok(current)
}

/// Appends a table to the array of tables at `path`.
fn append_table(root: &mut Table, path: &[String]) -> Read<()> {
    let (last, parents) = path.split_last().ok_or("an empty header")?;
    let parent = table_at(root, parents)?;
    match parent
        .entry(last.clone())
        .or_insert_with(|| Value::Array(Vec::new()))
    {
        Value::Array(items) if items.iter().all(|item| matches!(item, Value::Table(_))) => {
            items.push(Value::Table(Table::new()));
            Ok(())
        }
        _ => Err(format!("`{last}` is not an array of tables")),
    }
}

/// Puts `value` at the dotted `keys` of `table`, unless a value is there.
fn insert(table: &mut Table, keys: &[String], value: Value) -> Read<()> {
    let (last, parents) = keys.split_last().ok_or("an empty key")?;
    let parent = table_at(table, parents)?;
    if parent.contains_key(last) {
        return Err(format!("the key `{last}` defined twice"));
    }
    parent.insert(last.clone(), value);
    Ok(())
}

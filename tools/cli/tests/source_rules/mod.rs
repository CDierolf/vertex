//! The check of ADR-0011's X3 over the repository's Rust sources and
//! manifests: items 1 to 4 of "What `forbid` and the check are", and that
//! `main` of the `vertex` command begins with the call of the exception.
//!
//! It reads text, and its lexing is its own. It is a tripwire against an
//! addition that nobody meant or nobody read, written as a list of
//! spellings, and not a proof that the sources hold no other `unsafe`
//! (ADR-0011). Wherever its reading could differ from rustc's, rustdoc's or
//! Cargo's, it takes the reading that refuses more.
//!
//! - [`repository`] finds and reads the files: every `.rs` file and every
//!   `Cargo.toml` below the repository's root, except under the root's
//!   `target/` and `.git/`, whose names are compared exactly, as Linux,
//!   where the checks and CI run, compares them.
//! - [`lexer`] sets comments and literals aside, as rustc does.
//! - [`manifest`] reads a manifest, as Cargo does, for item 3.
//! - [`docs`] and [`markdown`] read each item's documentation, as rustdoc
//!   does, for item 4.
//! - [`rules`] are items 1 to 4 and the start of `main`.

pub mod docs;
pub mod lexer;
pub mod manifest;
pub mod markdown;
pub mod pinned;
pub mod repository;
pub mod rules;

mod docs_tests;
mod lexer_tests;
mod manifest_tests;
mod markdown_tests;
mod repository_tests;
mod rules_cargo_tests;
mod rules_entry_tests;
mod rules_more_tests;
mod rules_start_tests;
mod rules_tests;

use std::fmt;

/// One thing a rule refuses: where it is, and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// A path relative to the repository's root, with `:line` when there is
    /// one.
    pub place: String,
    /// What is there, and which rule refuses it.
    pub what: String,
}

impl Finding {
    /// A finding at `place`.
    pub fn new(place: impl Into<String>, what: impl Into<String>) -> Self {
        Self {
            place: place.into(),
            what: what.into(),
        }
    }

    /// A finding at line `line` of `file`.
    pub fn at(file: &str, line: usize, what: impl Into<String>) -> Self {
        Self::new(format!("{file}:{line}"), what)
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.place, self.what)
    }
}

/// Fails the test with every finding, one to a line, if there is any.
pub fn assert_none(findings: &[Finding], rule: &str) {
    if findings.is_empty() {
        return;
    }
    let lines: Vec<String> = findings.iter().map(ToString::to_string).collect();
    panic!(
        "{rule} (ADR-0011, X3): {} finding(s)\n{}",
        findings.len(),
        lines.join("\n")
    );
}

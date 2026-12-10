//! Which doc comment lines item 4 reads together: each run of `///` lines,
//! or of `//!` lines, with nothing between them but plain comments and
//! blank lines, read on its own by [`super::markdown`]. rustdoc joins runs
//! into an item's documentation, across attributes and from a module's
//! declaration into its file; the rules hold however runs are joined, so
//! the test need not find which runs rustdoc joins.

use super::Finding;
use super::lexer::{Kind, lex, normalize};
use super::markdown::refused;
use std::collections::BTreeMap;

/// Every doc comment line of `sources` that item 4 refuses.
pub fn compiled_blocks_in(sources: &BTreeMap<String, String>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (path, text) in sources {
        let text = normalize(text);
        let tokens = lex(&text);
        let runs = tokens
            .chunk_by(|a, b| a.kind == b.kind)
            .filter(|run| matches!(run[0].kind, Kind::OuterDoc | Kind::InnerDoc));
        for run in runs {
            let lines: Vec<&str> = run.iter().map(|token| token.text).collect();
            for (index, what) in refused(&lines) {
                findings.push(Finding::at(
                    path,
                    run[index].line,
                    format!("item 4: {what}"),
                ));
            }
        }
    }
    findings
}

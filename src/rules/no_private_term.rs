//! A name from private work must not reach a public destination. The writer
//! keeps those names in a file of their own and hands it to the lint; they
//! cannot go in the declaration, which is delivered with the text.
//!
//! The rule reads the source as written, line by line: the declaration,
//! code and a link's target carry a name out as surely as prose does.
//! Letter case is ignored, since a repository's name is capitalized in
//! prose and not in a URL.

use super::Finding;
use crate::doc::Document;

pub const ID: &str = "no-private-term";

pub fn check(doc: &Document, terms: &[String], out: &mut Vec<Finding>) {
    let terms: Vec<(&String, String)> = terms.iter().map(|t| (t, t.to_lowercase())).collect();
    for (n, line) in doc.src.lines().enumerate() {
        let line = line.to_lowercase();
        for (term, lowered) in &terms {
            if let Some(at) = line.find(lowered.as_str()) {
                out.push(Finding {
                    rule: ID,
                    line: n + 1,
                    column: line[..at].chars().count() + 1,
                    message: format!(
                        "公開先に出せない語「{term}」が残っている。言い換えるか、消す"
                    ),
                });
            }
        }
    }
}

/// The names in a list: one per line, blank lines skipped.
pub fn terms(list: &str) -> Vec<String> {
    list.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(String::from)
        .collect()
}

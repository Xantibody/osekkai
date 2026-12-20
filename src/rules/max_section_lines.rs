//! A section that runs long gets split into chapters. A section is the text
//! directly under a heading, up to the next heading of any depth, so a title
//! is not charged for the chapters beneath it; the blocks before the first
//! heading form a section too.
//!
//! Code blocks and images are not counted. A diagram or a screenshot is taken
//! in at a glance however many source lines it spans, and counting them made
//! writers drop nodes and sentences until the number passed.

use std::sync::LazyLock;

use markdown::mdast::Node;
use regex::Regex;

use super::Finding;
use crate::doc::{rendered_lines, start, Document};

/// `![alt](url)`, `![alt][ref]` and `<img ...>`.
static IMAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"!\[[^\]]*\](?:\([^)]*\)|\[[^\]]*\])|<img\b[^>]*>").expect("valid regex")
});

pub const ID: &str = "max-section-lines";
// AIDEV-NOTE: 13, not the first guess of 12 (four three-line bullets): in
// the author's records the rule most often fired at exactly 13 lines, and
// writers passed it by trimming words, not by splitting the chapter.
const MAX_LINES: usize = 13;

pub(super) fn limit() -> String {
    format!("1 節は {MAX_LINES} 行まで（見た目の行数。コードブロックと画像は数えない）")
}

pub fn check(doc: &Document, out: &mut Vec<Finding>) {
    let Some(blocks) = doc.root.children() else {
        return;
    };
    let mut i = 0;
    while i < blocks.len() {
        let head = &blocks[i];
        let body_start = if is_heading(head) { i + 1 } else { i };
        let mut end = body_start;
        while end < blocks.len() && !is_heading(&blocks[end]) {
            end += 1;
        }
        let lines: usize = blocks[body_start..end]
            .iter()
            .map(|b| counted_lines(doc, b))
            .sum();
        if lines > MAX_LINES {
            let (line, column) = start(head);
            out.push(Finding {
                rule: ID,
                line,
                column,
                message: format!("1 節は {MAX_LINES} 行まで（見た目で {lines} 行）。章を分ける"),
            });
        }
        i = end.max(i + 1);
    }
}

/// Rendered lines of a block, leaving out code blocks, every line that holds
/// nothing but images (a table row of screenshots included) and the
/// delimiter row under a table's header, which a renderer draws as a rule.
fn counted_lines(doc: &Document, block: &Node) -> usize {
    if matches!(block, Node::Code(_)) {
        return 0;
    }
    let delimiter_row = matches!(block, Node::Table(_)).then_some(1);
    doc.visible_source(block)
        .lines()
        .enumerate()
        .filter(|(i, _)| Some(*i) != delimiter_row)
        .map(|(_, line)| IMAGE.replace_all(line, ""))
        .filter(|line| line.chars().any(|c| !c.is_whitespace() && c != '|'))
        .map(|line| rendered_lines(&line))
        .sum()
}

fn is_heading(node: &Node) -> bool {
    matches!(node, Node::Heading(_))
}

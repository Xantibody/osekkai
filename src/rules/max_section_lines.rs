//! A section that runs long gets split into chapters. A section is the text
//! directly under a heading, up to the next heading of any depth, so a title
//! is not charged for the chapters beneath it; the blocks before the first
//! heading form a section too.
//!
//! Code blocks and images are not counted. A diagram or a screenshot is taken
//! in at a glance however many source lines it spans, and counting them made
//! writers drop nodes and sentences until the number passed.
//!
//! The closing of a report is not counted either: the bare URL lines the
//! hand-over puts last, and the one-line question that may follow them, close
//! the document and not its last section.

use std::sync::LazyLock;

use markdown::mdast::Node;
use regex::Regex;

use super::Finding;
use crate::doc::{plain_text, rendered_lines, start, Document};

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
    format!("1 節は {MAX_LINES} 行まで（見た目の行数。コードブロック、画像、文書の最後に置く URL の行とそのあとの 1 行の問いは数えない）")
}

pub fn check(doc: &Document, out: &mut Vec<Finding>) {
    let Some(blocks) = doc.root.children() else {
        return;
    };
    let blocks = &blocks[..closing_start(blocks)];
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

/// Index of the first block of the closing, `blocks.len()` when the document
/// has none. The closing is the bare URL lines at the very end and the
/// question that may follow them, in a paragraph of its own or on the line
/// right under the last URL, which Markdown joins into the URL's paragraph.
/// A last paragraph that is not one question, or has no URL before it, is
/// body text however short.
fn closing_start(blocks: &[Node]) -> usize {
    let Some((urls, rest)) = blocks.last().and_then(leading_urls) else {
        return blocks.len();
    };
    if !rest.is_empty() && !is_question_line(rest) {
        return blocks.len();
    }
    let last = blocks.len() - 1;
    let url_paragraphs = blocks[..last]
        .iter()
        .rev()
        .take_while(|b| is_bare_urls(b))
        .count();
    if urls + url_paragraphs == 0 {
        blocks.len()
    } else {
        last - url_paragraphs
    }
}

/// The number of bare URLs a paragraph opens with, and the inline nodes
/// after them.
fn leading_urls(block: &Node) -> Option<(usize, &[Node])> {
    let Node::Paragraph(paragraph) = block else {
        return None;
    };
    let mut urls = 0;
    let mut rest = paragraph.children.as_slice();
    while let Some((first, tail)) = rest.split_first() {
        match first {
            Node::Link(link) if matches!(link.children.as_slice(), [Node::Text(t)] if t.value == link.url) =>
            {
                urls += 1;
            }
            Node::Text(t) if t.value.trim().is_empty() => {}
            Node::Break(_) => {}
            _ => break,
        }
        rest = tail;
    }
    Some((urls, rest))
}

/// A paragraph that holds nothing but URLs written bare, one or more.
fn is_bare_urls(block: &Node) -> bool {
    leading_urls(block).is_some_and(|(urls, rest)| urls > 0 && rest.is_empty())
}

/// One sentence on one line that ends with a question mark. Text that runs
/// over several lines or sentences is body text even when it ends by asking
/// something.
fn is_question_line(inline: &[Node]) -> bool {
    if inline.iter().any(|n| matches!(n, Node::Break(_))) {
        return false;
    }
    let text: String = inline.iter().map(plain_text).collect();
    let text = text.trim();
    !text.contains(['\n', '。']) && text.ends_with(['？', '?'])
}

fn is_heading(node: &Node) -> bool {
    matches!(node, Node::Heading(_))
}

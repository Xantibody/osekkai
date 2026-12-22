//! A parsed Markdown document with the helpers rules need.

use std::sync::LazyLock;

use markdown::mdast::Node;
use markdown::{to_mdast, ParseOptions};
use regex::Regex;

use crate::state::{ParseError, State};

pub struct Document {
    pub src: String,
    pub root: Node,
    /// The reader state declared in the document, if a declaration comment exists.
    pub declaration: Option<Declaration>,
}

/// `<!-- osekkai: unknown=鈴木,APM purpose=inform -->` as found in the document.
/// GitHub does not render HTML comments, so the declaration can stay in a PR body.
pub struct Declaration {
    pub state: Result<State, ParseError>,
    /// Index among the top-level blocks; the declaration belongs at 0.
    pub index: usize,
    pub line: usize,
}

static DECLARATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)^<!--\s*osekkai:\s*(.*?)\s*-->$").expect("valid regex"));

impl Document {
    pub fn parse(src: &str) -> Self {
        // GFM so tables, task lists and autolink literals parse the way GitHub renders PR bodies.
        let root = to_mdast(src, &ParseOptions::gfm()).expect("markdown has no syntax errors");
        let declaration = find_declaration(&root);
        Self {
            src: src.to_owned(),
            root,
            declaration,
        }
    }
}

fn find_declaration(root: &Node) -> Option<Declaration> {
    root.children()?
        .iter()
        .enumerate()
        .find_map(|(index, block)| {
            let Node::Html(html) = block else { return None };
            let body = DECLARATION.captures(html.value.trim())?.get(1)?.as_str();
            Some(Declaration {
                state: State::parse(body),
                index,
                line: start(block).0,
            })
        })
}

/// 1-based start line and column of a node, (0, 0) when unknown.
pub fn start(node: &Node) -> (usize, usize) {
    node.position()
        .map(|p| (p.start.line, p.start.column))
        .unwrap_or((0, 0))
}

/// Depth-first visit of every node.
pub fn walk<'a>(node: &'a Node, f: &mut dyn FnMut(&'a Node)) {
    f(node);
    if let Some(children) = node.children() {
        for child in children {
            walk(child, f);
        }
    }
}

/// Concatenated text of a node, skipping code spans, raw HTML and links.
/// Links are skipped whole: an autolinked URL is a Text child of the Link,
/// and its colons and periods are not prose.
pub fn plain_text(node: &Node) -> String {
    fn collect(node: &Node, out: &mut String) {
        match node {
            Node::Text(t) => out.push_str(&t.value),
            Node::Link(_) => {}
            _ => {
                if let Some(children) = node.children() {
                    for child in children {
                        collect(child, out);
                    }
                }
            }
        }
    }
    let mut out = String::new();
    collect(node, &mut out);
    out
}

/// The paragraph that opens a list item, if any.
pub fn first_paragraph(item: &markdown::mdast::ListItem) -> Option<&Node> {
    item.children
        .iter()
        .find(|c| matches!(c, Node::Paragraph(_)))
}

impl Document {
    /// The source text a node was parsed from, empty when the position is unknown.
    pub fn source_of(&self, node: &Node) -> &str {
        node.position()
            .map(|p| &self.src[p.start.offset..p.end.offset])
            .unwrap_or("")
    }

    /// The source of a node without what a renderer hides: a link keeps its
    /// text and loses its target. Line breaks stay where the source has them.
    pub fn visible_source(&self, node: &Node) -> String {
        let Some(whole) = node.position() else {
            return String::new();
        };
        let mut hidden = Vec::new();
        walk(node, &mut |n| {
            if !matches!(n, Node::Link(_) | Node::LinkReference(_)) {
                return;
            }
            let (Some(link), Some(children)) = (n.position(), n.children()) else {
                return;
            };
            let text = children
                .first()
                .and_then(Node::position)
                .zip(children.last().and_then(Node::position));
            if let Some((first, last)) = text {
                hidden.push(link.start.offset..first.start.offset);
                hidden.push(last.end.offset..link.end.offset);
            }
        });
        // AIDEV-NOTE: the parser returns a URL written as a link's text as a
        // link inside the link, so the ranges come nested and out of order.
        hidden.sort_by_key(|range| range.start);
        let mut out = String::new();
        let mut at = whole.start.offset;
        for range in hidden {
            if range.start > at {
                out.push_str(&self.src[at..range.start]);
            }
            at = at.max(range.end);
        }
        out.push_str(&self.src[at..whole.end.offset]);
        out
    }
}

// AIDEV-NOTE: 40 full-width characters per rendered line is a guess at how a
// GitHub PR body wraps; plan 未決事項 4 decides the real unit.
const CELLS_PER_LINE: usize = 80;

/// Lines a reader sees when `src` is rendered: each source line wrapped at
/// `CELLS_PER_LINE` display cells, never less than one.
pub fn rendered_lines(src: &str) -> usize {
    use unicode_width::UnicodeWidthStr;
    src.lines()
        .map(|l| l.trim().width().div_ceil(CELLS_PER_LINE).max(1))
        .sum()
}

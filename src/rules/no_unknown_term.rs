//! A term the reader does not know must not reach them as it stands. The
//! writer lists those terms in the declaration; whether each one is
//! reworded, replaced by its explanation or cut is the skill's call, so the
//! rule only finds the ones still in the text.

use markdown::mdast::Node;

use super::Finding;
use crate::doc::{start, walk, Document};
use crate::state::State;

pub const ID: &str = "no-unknown-term";

pub fn check(doc: &Document, state: &State, out: &mut Vec<Finding>) {
    if state.unknown.is_empty() {
        return;
    }
    walk(&doc.root, &mut |node| {
        if !matches!(
            node,
            Node::Paragraph(_)
                | Node::Heading(_)
                | Node::TableCell(_)
                | Node::Code(_)
                | Node::Definition(_)
        ) {
            return;
        }
        let text = written_text(node);
        for term in state.unknown.iter().filter(|t| text.contains(t.as_str())) {
            let (line, column) = start(node);
            out.push(Finding {
                rule: ID,
                line,
                column,
                message: format!(
                    "読み手は「{term}」を知らない。言い換えるか、説明に置き換えるか、消す"
                ),
            });
        }
    });
}

/// Everything a node writes down: its words, link text and bare URLs, and
/// also code and the targets of links and images. A reader who copies a
/// command or follows a link meets the term there too. The targets come
/// after all the words, so a term that runs into a link's text stays whole.
// AIDEV-NOTE: code and link targets were skipped at first, since a setting
// name cannot be reworded; the author chose to search them as well.
fn written_text(node: &Node) -> String {
    let mut words = String::new();
    let mut targets = String::new();
    walk(node, &mut |n| match n {
        Node::Text(t) => words.push_str(&t.value),
        Node::InlineCode(c) => push_apart(&mut words, &c.value),
        Node::Code(c) => push_apart(&mut words, &c.value),
        Node::Link(l) => push_apart(&mut targets, &l.url),
        Node::Image(i) => push_apart(&mut targets, &i.url),
        Node::Definition(d) => push_apart(&mut targets, &d.url),
        _ => {}
    });
    words + &targets
}

/// Code and a target are set apart from the words around them, so a term is
/// not found across the joint.
fn push_apart(out: &mut String, piece: &str) {
    out.push(' ');
    out.push_str(piece);
    out.push(' ');
}

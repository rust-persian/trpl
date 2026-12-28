//! The «in this page» panel: the headings of a chapter or a project.
//! It is shown on the left side as a tree; `toc.js` turns it into a drawer on
//! narrow screens and `outline.js` highlights the heading that is being read.

use std::{iter::Peekable, slice::Iter};

use maud::{Html, html};

/// One line of the panel.
pub struct OutlineItem {
    /// 1 to 6, like `<h1>` … `<h6>`.
    pub level: u8,
    pub text: String,
    /// `#id`, or the address of another page of the project plus `#id`.
    pub href: String,
    /// The number of that other page, already in Persian digits.
    pub other_page: Option<String>,
}

/// One heading of the tree and the smaller headings under it.
struct Node<'a> {
    item: &'a OutlineItem,
    children: Vec<Node<'a>>,
}

/// Takes from `items` every heading that is below `parent_level`.
///
/// It stops at the first heading that is as big as the parent (or bigger) and
/// leaves it in `items`, so the caller can use it. A skipped level (an `<h4>`
/// right after an `<h2>`) simply becomes a child of that `<h2>`.
fn branch<'a>(items: &mut Peekable<Iter<'a, OutlineItem>>, parent_level: u8) -> Vec<Node<'a>> {
    let mut nodes = Vec::new();

    while let Some(item) = items.next_if(|item| item.level > parent_level) {
        // The function calls itself to collect the children of `item`.
        let children = branch(items, item.level);
        nodes.push(Node { item, children });
    }

    nodes
}

/// `None` when there is no heading, so no empty box is drawn.
pub fn outline_panel(items: &[OutlineItem]) -> Option<Html> {
    if items.is_empty() {
        return None;
    }

    // Level 0 is above `<h1>`, so every heading is taken.
    let tree = branch(&mut items.iter().peekable(), 0);

    Some(html! {
        aside class="outline" {
            nav aria-label="عنوان‌های این صفحه" {
                p class="outline-title" { "در این صفحه" }
                (tree_list(&tree, 0))
            }
        }
    })
}

/// One `<ol>` of the tree; a heading with children has another `<ol>` inside.
fn tree_list(nodes: &[Node<'_>], depth: usize) -> Html {
    html! {
        ol class=(if depth == 0 { "outline-list" } else { "outline-sub" }) {
            @for node in nodes {
                li class=(format!("level-{} depth-{depth}", node.item.level)) {
                    (outline_link(node.item))
                    @if !node.children.is_empty() {
                        (tree_list(&node.children, depth + 1))
                    }
                }
            }
        }
    }
}

fn outline_link(item: &OutlineItem) -> Html {
    let persian = is_persian(&item.text);

    html! {
        a href=(item.href) {
            span class="outline-text"
                 lang=(if persian { "fa" } else { "en" })
                 dir=(if persian { "rtl" } else { "ltr" }) {
                (item.text)
            }
            @if let Some(page) = &item.other_page {
                span class="outline-page" { "ص " (page) }
            }
        }
    }
}

/// Has the text any Persian letter? `dir="auto"` is not enough: a Persian
/// heading may start with an English word such as «Rust».
fn is_persian(text: &str) -> bool {
    text.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(level: u8) -> OutlineItem {
        OutlineItem {
            level,
            text: format!("h{level}"),
            href: format!("#h{level}"),
            other_page: None,
        }
    }

    /// `h2(h3 h4)` means: an `<h2>` with two children.
    fn shape(nodes: &[Node<'_>]) -> String {
        nodes
            .iter()
            .map(|node| {
                if node.children.is_empty() {
                    node.item.text.clone()
                } else {
                    format!("{}({})", node.item.text, shape(&node.children))
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn tree_of(levels: &[u8]) -> String {
        let items: Vec<_> = levels.iter().copied().map(item).collect();

        shape(&branch(&mut items.iter().peekable(), 0))
    }

    #[test]
    fn smaller_headings_are_children() {
        assert_eq!(tree_of(&[1, 2, 3, 3, 2]), "h1(h2(h3 h3) h2)");
    }

    #[test]
    fn a_skipped_level_is_still_a_child() {
        assert_eq!(tree_of(&[2, 4, 3]), "h2(h4 h3)");
    }

    #[test]
    fn a_bigger_heading_starts_a_new_root() {
        assert_eq!(tree_of(&[3, 2, 3]), "h3 h2(h3)");
    }
}

//! Limits on Markdown that users write.
//!
//! The size limit alone is not enough. Some small texts are very expensive to
//! render: thousands of nested quotes, or a long list of link definitions that
//! is read again for every one of thousands of blocks.

use pulldown_cmark::{Event, Options, Parser};

use crate::render::link_definitions;

/// How deep lists, quotes and so on may be inside each other.
const MAX_NESTING: usize = 32;
/// Blocks (paragraphs, headings, …) of one text.
const MAX_BLOCKS: usize = 2_000;
/// `<` characters in raw HTML. Code blocks are not counted.
const MAX_HTML_TAGS: usize = 500;
/// All `[label]: address` lines together.
const MAX_LINK_DEFS_BYTES: usize = 8 * 1024;

/// `true` when rendering `markdown` would cost far more than a real text does.
pub fn is_too_complex(markdown: &str) -> bool {
    let mut depth = 0_usize;
    let mut blocks = 0_usize;
    let mut tags = 0_usize;

    for event in Parser::new_ext(markdown, Options::ENABLE_TABLES) {
        match event {
            Event::Start(_) => {
                if depth == 0 {
                    blocks += 1;
                }
                depth += 1;
            }
            Event::End(_) => depth = depth.saturating_sub(1),
            Event::Rule if depth == 0 => blocks += 1,
            Event::Html(html) | Event::InlineHtml(html) => tags += html.matches('<').count(),
            _ => {}
        }

        if depth > MAX_NESTING || blocks > MAX_BLOCKS || tags > MAX_HTML_TAGS {
            return true;
        }
    }

    link_definitions(markdown).len() > MAX_LINK_DEFS_BYTES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_normal_text_is_fine() {
        let text = "## عنوان\n\n- یک\n  - دو\n\n> نقل [قول][x]\n\n[x]: https://example.com";

        assert!(!is_too_complex(text));
    }

    #[test]
    fn very_deep_nesting_is_refused() {
        let text = format!("{} متن", ">".repeat(100));

        assert!(is_too_complex(&text));
    }

    #[test]
    fn too_many_blocks_are_refused() {
        assert!(is_too_complex(&"متن\n\n".repeat(MAX_BLOCKS + 1)));
    }

    #[test]
    fn too_many_link_definitions_are_refused() {
        let text: String = (0..1_000)
            .map(|n| format!("[l{n}]: https://example.com/{n}\n"))
            .collect();

        assert!(is_too_complex(&text));
    }
}

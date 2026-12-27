//! The headings of a chapter or a project, for the «in this page» panel.
//!
//! The headings are read from the HTML that is really sent to the reader, so
//! the text (Persian when it is translated) and the `id` always match.

use std::collections::HashSet;

use crate::views::description_from_html;

/// One heading of a page.
pub struct Heading {
    /// 1 for `<h1>` … 6 for `<h6>`.
    pub level: u8,
    /// The `id` in the page; `#id` jumps to the heading.
    pub id: String,
    /// The text without any tag.
    pub text: String,
}

/// Reads the heading at the start of `html` (the HTML of one heading block).
///
/// Two headings with the same text would get the same `id`, and a link could
/// only reach the first one. So a repeated `id` becomes `id-1`, `id-2`, …
/// and `html` is changed to match. `used` remembers the ids of the headings
/// before this one.
///
/// Returns `None` if the block has no heading with an `id` and a text.
pub fn register_heading(html: &mut String, used: &mut HashSet<String>) -> Option<Heading> {
    let level = heading_level(html)?;
    // Everything up to the first `>` is the opening tag: `<h2 id="…">`.
    let open_end = html.find('>')?;
    let id = id_of(&html[..open_end])?;
    let text = description_from_html(html);

    if id.is_empty() || text.is_empty() {
        return None;
    }

    let unique = unique_id(&id, used);

    if unique != id {
        rename(html, &id, &unique);
    }

    Some(Heading {
        level,
        id: unique,
        text,
    })
}

/// `<h3 …` -> `3`.
fn heading_level(html: &str) -> Option<u8> {
    let digit = html.trim_start().strip_prefix("<h")?.chars().next()?;
    let level = u8::try_from(digit.to_digit(10)?).ok()?;

    (1..=6).contains(&level).then_some(level)
}

/// The value of `id="…"` in an opening tag.
fn id_of(open_tag: &str) -> Option<String> {
    let (_, after) = open_tag.split_once(" id=\"")?;
    let (value, _) = after.split_once('"')?;

    Some(value.to_string())
}

fn unique_id(base: &str, used: &mut HashSet<String>) -> String {
    let mut candidate = base.to_string();
    let mut number = 0;

    // `insert` returns `false` when the value is already in the set.
    while !used.insert(candidate.clone()) {
        number += 1;
        candidate = format!("{base}-{number}");
    }

    candidate
}

/// Changes the `id` of the heading and the address of its link to itself.
fn rename(html: &mut String, old: &str, new: &str) {
    *html = html.replacen(&format!(" id=\"{old}\""), &format!(" id=\"{new}\""), 1);

    // The link may be percent-encoded (Persian ids), so it is not searched
    // by its value: everything between `href="#` and the next `"` is replaced.
    let Some(start) = html.find("href=\"#") else {
        return;
    };
    let value_start = start + "href=\"#".len();

    if let Some(length) = html[value_start..].find('"') {
        html.replace_range(value_start..value_start + length, new);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_level_id_and_text() {
        let mut html = "<h3 id=\"a-b\"><a href=\"#a-b\">A <code>b</code></a></h3>\n".to_string();
        let heading = register_heading(&mut html, &mut HashSet::new()).expect("a heading");

        assert_eq!(heading.level, 3);
        assert_eq!(heading.id, "a-b");
        assert_eq!(heading.text, "A b");
    }

    #[test]
    fn a_repeated_id_gets_a_number() {
        let mut used = HashSet::new();
        let original = "<h2 id=\"x\"><a href=\"#x\">X</a></h2>";

        let mut first = original.to_string();
        let mut second = original.to_string();
        register_heading(&mut first, &mut used);
        register_heading(&mut second, &mut used);

        assert_eq!(first, original);
        assert_eq!(second, "<h2 id=\"x-1\"><a href=\"#x-1\">X</a></h2>");
    }

    #[test]
    fn other_html_is_not_a_heading() {
        let mut html = "<hr id=\"x\">".to_string();

        assert!(register_heading(&mut html, &mut HashSet::new()).is_none());
    }
}

//! Automatic checks of one translated block against its English source.
//! They catch the mistakes that a human reviewer easily misses.

use std::collections::BTreeSet;

use book_core::{BlockKind, split_blocks};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag};

/// The parts of a text that a translation must not change.
#[derive(Default)]
struct Shape {
    code: BTreeSet<String>,
    links: Vec<String>,
    heading: Option<HeadingLevel>,
    items: usize,
    rows: usize,
}

fn shape(text: &str, link_defs: &str) -> Shape {
    // The definitions are needed to resolve links such as `[text][label]`.
    let full = format!("{text}\n\n{link_defs}");
    let mut shape = Shape::default();

    for event in Parser::new_ext(&full, Options::ENABLE_TABLES) {
        match event {
            Event::Code(code) => {
                shape.code.insert(code.to_string());
            }
            Event::Start(Tag::Link { dest_url, .. }) => shape.links.push(dest_url.to_string()),
            Event::Start(Tag::Heading { level, .. }) => shape.heading = Some(level),
            Event::Start(Tag::Item) => shape.items += 1,
            Event::Start(Tag::TableRow) => shape.rows += 1,
            _ => {}
        }
    }

    shape.links.sort();
    shape
}

/// Returns the problems of `body`. An empty list means it can be saved.
pub fn problems(kind: &BlockKind, source: &str, body: &str, link_defs: &str) -> Vec<String> {
    let mut found = Vec::new();

    if body.is_empty() {
        found.push("ترجمه خالی است".to_string());
        return found;
    }

    // The same limits as the website itself.
    if body.len() > 100_000 || body.contains("<!-- block ") || book_core::is_too_complex(body) {
        found.push("متن را سایت هم قبول نمی‌کند (طول، ساختار یا <!-- block)".to_string());
        return found;
    }

    let parts = split_blocks(body);
    let same_kind = match kind {
        // One long English paragraph may become several Persian ones.
        BlockKind::Paragraph | BlockKind::Html => parts
            .iter()
            .all(|p| matches!(p.kind(), BlockKind::Paragraph | BlockKind::Html)),
        _ => parts.len() == 1 && parts[0].kind().as_str() == kind.as_str(),
    };

    if !same_kind {
        found.push(format!(
            "نوع بلوک عوض شده است (باید {} باشد)",
            kind.as_str()
        ));
    }

    let english = shape(source, link_defs);
    let persian = shape(body, link_defs);

    let missing: Vec<&String> = english.code.difference(&persian.code).collect();
    let extra: Vec<&String> = persian.code.difference(&english.code).collect();

    if !missing.is_empty() {
        found.push(format!("کد درون‌خطی حذف یا عوض شده: {missing:?}"));
    }
    if !extra.is_empty() {
        found.push(format!("کد درون‌خطی اضافه شده: {extra:?}"));
    }
    if english.links != persian.links {
        found.push(format!(
            "لینک‌ها فرق دارند: اصل {:?} ، ترجمه {:?}",
            english.links, persian.links
        ));
    }
    if english.heading != persian.heading {
        found.push("سطح عنوان (#) فرق دارد".to_string());
    }
    if english.items != persian.items {
        found.push(format!(
            "تعداد موارد لیست: اصل {} ، ترجمه {}",
            english.items, persian.items
        ));
    }
    if english.rows != persian.rows {
        found.push("تعداد ردیف‌های جدول فرق دارد".to_string());
    }
    if source.starts_with("> Note:") && !body.starts_with("> نکته:") {
        found.push("کادر باید با «> نکته:» شروع شود".to_string());
    }
    if source.starts_with("> Warning:") && !body.starts_with("> هشدار:") {
        found.push("کادر باید با «> هشدار:» شروع شود".to_string());
    }

    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFS: &str = "[the book]: https://example.com/book";

    #[test]
    fn a_good_translation_passes() {
        let found = problems(
            &BlockKind::Paragraph,
            "Read [the book] and run `cargo run`.",
            "[کتاب][the book] را بخوانید.\n\nسپس `cargo run` را اجرا کنید.",
            DEFS,
        );

        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_translated_link_label_is_caught() {
        let found = problems(
            &BlockKind::Paragraph,
            "Read [the book].",
            "[کتاب] را بخوانید.",
            DEFS,
        );

        assert_eq!(found.len(), 1);
    }

    #[test]
    fn a_lost_list_item_is_caught() {
        let found = problems(&BlockKind::List, "- a\n- b", "- الف", "");

        assert_eq!(found.len(), 1);
    }
}

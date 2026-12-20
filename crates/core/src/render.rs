use crate::block::BlockKind;
use crate::code::code_html;
use pulldown_cmark::{
    CodeBlockKind, CowStr, Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd, html,
};

/// Returns the reference link definitions of a chapter, in source order.
pub fn link_definitions(markdown: &str) -> String {
    let parser = Parser::new(markdown);

    let mut spans: Vec<_> = parser
        .reference_definitions()
        .iter()
        .map(|(_, def)| def.span.clone())
        .collect();

    spans.sort_by_key(|span| span.start);

    spans
        .into_iter()
        .map(|s| markdown[s].trim_end())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Renders one block to HTML. `link_defs` are the chapter's reference
/// link definitions, so `[text][label]` links keep working.
pub fn render_html(kind: &BlockKind, source: &str, link_defs: &str) -> String {
    render_html_with_ids(kind, source, source, link_defs)
}

/// Like `render_html`, but the heading `id` comes from `id_source`
/// (the original English text) instead of `source`.
///
/// Why: a translated heading is Persian, but the links of the book point to
/// the English ids (`page.html#what-is-ownership`). If the id followed the
/// translation, those links would stop working.
pub fn render_html_with_ids(
    kind: &BlockKind,
    source: &str,
    id_source: &str,
    link_defs: &str,
) -> String {
    if let BlockKind::Html = kind {
        // Comments are notes for the book's authors, not content.
        return if source.trim_start().starts_with("<!--") {
            String::new()
        } else {
            source.to_string()
        };
    }

    // Only a heading block has an id that must be fixed.
    let heading_id = match kind {
        BlockKind::Heading => heading_slug(id_source),
        _ => None,
    };

    let full = format!("{source}\n\n{link_defs}");
    let events = prepare_events(
        Parser::new_ext(&full, Options::ENABLE_TABLES).collect(),
        heading_id.as_deref(),
    );

    let mut html_buf = String::new();
    html::push_html(&mut html_buf, events.into_iter());

    html_buf
}

/// The id of the first heading in `markdown`: `## What Is Ownership?`
/// -> `what-is-ownership`. Returns `None` if there is no usable heading.
fn heading_slug(markdown: &str) -> Option<String> {
    let mut text = String::new();
    let mut in_heading = false;

    for event in Parser::new(markdown) {
        match event {
            Event::Start(Tag::Heading { .. }) => in_heading = true,
            Event::End(TagEnd::Heading(_)) => break,
            Event::Text(t) | Event::Code(t) if in_heading => text.push_str(&t),
            _ => {}
        }
    }

    let slug = slugify(&text);

    (!slug.is_empty()).then_some(slug)
}

/// Adds heading ids (and a link to them), removes hidden (`# `) lines from
/// Rust code and turns fenced code blocks into highlighted HTML.
///
/// If `heading_id` is given, every heading uses it as its id; otherwise
/// the id is made from the heading's own text.
fn prepare_events<'a>(events: Vec<Event<'a>>, heading_id: Option<&str>) -> Vec<Event<'a>> {
    let mut out = Vec::with_capacity(events.len());
    // Set while we are inside a code block: (info string, collected text).
    let mut code: Option<(String, String)> = None;
    // True while we are inside a heading whose text we wrapped in a link.
    let mut heading_link = false;

    for (i, event) in events.iter().enumerate() {
        match event {
            Event::Start(Tag::Heading {
                level,
                id: None,
                classes,
                attrs,
            }) => {
                let mut text = String::new();
                let mut has_link = false;

                for next in &events[i + 1..] {
                    match next {
                        Event::End(TagEnd::Heading(_)) => break,
                        Event::Text(t) | Event::Code(t) => text.push_str(t),
                        // A link inside a link is invalid HTML.
                        Event::Start(Tag::Link { .. }) => has_link = true,
                        _ => {}
                    }
                }

                let slug = match heading_id {
                    Some(id) => id.to_string(),
                    None => slugify(&text),
                };

                out.push(Event::Start(Tag::Heading {
                    level: *level,
                    id: Some(slug.clone().into()),
                    classes: classes.clone(),
                    attrs: attrs.clone(),
                }));

                // Clicking a heading (h2 to h6) moves the browser to its anchor.
                let linkable = matches!(
                    *level,
                    HeadingLevel::H2
                        | HeadingLevel::H3
                        | HeadingLevel::H4
                        | HeadingLevel::H5
                        | HeadingLevel::H6
                );

                if linkable && !has_link && !slug.is_empty() {
                    out.push(Event::Start(Tag::Link {
                        link_type: LinkType::Inline,
                        dest_url: format!("#{slug}").into(),
                        title: CowStr::from(""),
                        id: CowStr::from(""),
                    }));
                    heading_link = true;
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if heading_link {
                    out.push(Event::End(TagEnd::Link));
                    heading_link = false;
                }

                out.push(event.clone());
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let info = match kind {
                    CodeBlockKind::Fenced(info) => info.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };

                code = Some((info, String::new()));
            }
            // Inside a code block the text arrives line by line: collect it.
            Event::Text(t) => match code.as_mut() {
                Some((_, text)) => text.push_str(t),
                None => out.push(event.clone()),
            },
            Event::End(TagEnd::CodeBlock) => {
                if let Some((info, text)) = code.take() {
                    out.push(Event::Html(code_html(&info, &text).into()));
                }
            }
            _ => out.push(event.clone()),
        }
    }

    out
}

fn slugify(text: &str) -> String {
    let mut slug = String::new();

    for c in text.trim().chars() {
        if c.is_whitespace() {
            slug.push('-');
        } else if c.is_alphanumeric() || c == '_' || c == '-' {
            slug.extend(c.to_lowercase());
        }
    }

    slug
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translated_heading_keeps_the_english_id() {
        let html = render_html_with_ids(
            &BlockKind::Heading,
            "## مالکیت چیست؟",
            "## What Is Ownership?",
            "",
        );

        assert!(html.contains("id=\"what-is-ownership\""));
        assert!(html.contains("href=\"#what-is-ownership\""));
    }

    #[test]
    fn untranslated_heading_uses_its_own_text() {
        let html = render_html(&BlockKind::Heading, "## What Is Ownership?", "");

        assert!(html.contains("id=\"what-is-ownership\""));
    }
}

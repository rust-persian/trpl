use crate::block::BlockKind;
use crate::code::code_html;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd, html};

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
    if let BlockKind::Html = kind {
        // Comments are notes for the book's authors, not content.
        return if source.trim_start().starts_with("<!--") {
            String::new()
        } else {
            source.to_string()
        };
    }

    let full = format!("{source}\n\n{link_defs}");
    let events = prepare_events(Parser::new_ext(&full, Options::ENABLE_TABLES).collect());

    let mut html_buf = String::new();
    html::push_html(&mut html_buf, events.into_iter());

    html_buf
}

/// Adds heading ids, removes hidden (`# `) lines from Rust code
/// and turns fenced code blocks into highlighted HTML.
fn prepare_events(events: Vec<Event<'_>>) -> Vec<Event<'_>> {
    let mut out = Vec::with_capacity(events.len());
    // Set while we are inside a code block: (info string, collected text).
    let mut code: Option<(String, String)> = None;

    for (i, event) in events.iter().enumerate() {
        match event {
            Event::Start(Tag::Heading {
                             level,
                             id: None,
                             classes,
                             attrs,
                         }) => {
                let mut text = String::new();

                for next in &events[i + 1..] {
                    match next {
                        Event::End(TagEnd::Heading(_)) => break,
                        Event::Text(t) | Event::Code(t) => text.push_str(t),
                        _ => {}
                    }
                }

                out.push(Event::Start(Tag::Heading {
                    level: *level,
                    id: Some(slugify(&text).into()),
                    classes: classes.clone(),
                    attrs: attrs.clone(),
                }));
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

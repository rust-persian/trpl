mod highlight;
use highlight::Lang;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd, html};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::ops::Range;

pub const UPSTREAM_REPO: &str = "https://github.com/rust-lang/book";
pub const LICENSE_MIT_URL: &str = "https://github.com/rust-lang/book/blob/main/LICENSE-MIT";
pub const LICENSE_APACHE_URL: &str = "https://github.com/rust-lang/book/blob/main/LICENSE-APACHE";

#[derive(Debug, Clone, Copy)]
pub enum BlockKind {
    Heading,
    Paragraph,
    Code,
    Quote,
    Html,
    List,
    Table,
    Other,
}

impl BlockKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Heading => "heading",
            Self::Paragraph => "paragraph",
            Self::Code => "code",
            Self::Quote => "quote",
            Self::Html => "html",
            Self::List => "list",
            Self::Table => "table",
            Self::Other => "other",
        }
    }
}

pub struct Block {
    position: usize,
    kind: BlockKind,
    source: String,
    hash: String,
}

impl Block {
    pub fn new(position: usize, kind: BlockKind, source: &str, hash: &str) -> Self {
        Self {
            position,
            kind,
            source: source.to_string(),
            hash: hash.to_string(),
        }
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn kind(&self) -> &BlockKind {
        &self.kind
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn hash(&self) -> &str {
        &self.hash
    }
}

/// Splits Markdown into its top-level blocks.
pub fn split_blocks(markdown: &str) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut depth: usize = 0;
    let mut start_range: Option<Range<usize>> = None;
    let mut current_kind = BlockKind::Other;
    let mut paragraph_has_text = false;

    let parser = Parser::new_ext(markdown, Options::ENABLE_TABLES);
    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    start_range = Some(range);
                    current_kind = match tag {
                        Tag::Paragraph => BlockKind::Paragraph,
                        Tag::Heading { .. } => BlockKind::Heading,
                        Tag::CodeBlock(_) => BlockKind::Code,
                        Tag::BlockQuote(_) => BlockKind::Quote,
                        Tag::List(_) => BlockKind::List,
                        Tag::Table(_) => BlockKind::Table,
                        Tag::HtmlBlock => BlockKind::Html,
                        _ => BlockKind::Other,
                    };
                    paragraph_has_text = false;
                }
                depth += 1;
            }
            Event::Text(t)
                if matches!(current_kind, BlockKind::Paragraph) && !t.trim().is_empty() =>
            {
                paragraph_has_text = true;
            }
            Event::Code(_) if matches!(current_kind, BlockKind::Paragraph) => {
                paragraph_has_text = true;
            }
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                if depth == 0
                    && let Some(s) = start_range.take()
                {
                    let source = &markdown[s];
                    let kind =
                        if matches!(current_kind, BlockKind::Paragraph) && !paragraph_has_text {
                            BlockKind::Html
                        } else {
                            current_kind
                        };
                    push_block(&mut blocks, kind, source);
                }
            }
            Event::Rule if depth == 0 => {
                let source = &markdown[range];

                push_block(&mut blocks, BlockKind::Other, source);
            }
            _ => {}
        }
    }

    blocks
}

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

/// Returns the hex SHA-256 of a block. Whitespace differences
/// are ignored for everything except code.
pub fn hash_source(kind: &BlockKind, source: &str) -> String {
    let normalized: String = match kind {
        BlockKind::Code => source.to_string(),
        _ => {
            let trimmed = source
                .lines()
                .map(|line| line.trim_start().trim_start_matches('>'))
                .collect::<Vec<&str>>()
                .join("\n");

            trimmed.split_whitespace().collect::<Vec<_>>().join(" ")
        }
    };

    let digest = Sha256::digest(normalized.as_bytes());

    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn push_block(blocks: &mut Vec<Block>, kind: BlockKind, source: &str) {
    let source = source.trim_end();
    let hash = hash_source(&kind, source);

    blocks.push(Block::new(blocks.len(), kind, source, &hash));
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

/// Builds `<pre><code class="language-…">…</code></pre>` with colored tokens.
/// Hidden Rust lines (`# code`) stay in the HTML, wrapped in
/// `<span class="boring">`, so the eye button can show them again.
fn code_html(info: &str, code: &str) -> String {
    let lang_name = info.split(' ').next().unwrap_or_default();
    let lang = Lang::from_info(lang_name);

    let (body, has_hidden) = if lang == Lang::Rust {
        highlight_rust(code)
    } else {
        (highlight::highlight(lang, code), false)
    };

    let mut html = String::from("<pre");

    // The JS adds the eye button only to blocks that have this class.
    if has_hidden {
        html.push_str(" class=\"has-hidden\"");
    }

    html.push_str("><code");

    // Same class as before (`language-rust,ignore`), so the CSS labels keep working.
    if !lang_name.is_empty() {
        html.push_str(" class=\"language-");
        highlight::escape_into(&mut html, lang_name);
        html.push('"');
    }

    html.push('>');
    html.push_str(&body);
    html.push_str("</code></pre>\n");

    html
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

/// Highlights Rust code piece by piece. Every run of hidden lines is
/// wrapped in `<span class="boring">`. Returns the HTML and whether
/// the code has any hidden line.
fn highlight_rust(code: &str) -> (String, bool) {
    let mut out = String::new();
    let mut has_hidden = false;

    for (hidden, text) in split_hidden_segments(code) {
        let colored = highlight::highlight(Lang::Rust, &text);

        if hidden {
            has_hidden = true;
            out.push_str("<span class=\"boring\">");
            out.push_str(&colored);
            out.push_str("</span>");
        } else {
            out.push_str(&colored);
        }
    }

    (out, has_hidden)
}

/// Rustdoc rules: `# code` is hidden, `## code` shows as `# code`.
/// Cuts the code into runs of lines with the same state:
/// `(is_hidden, text)`. The `# ` marker is removed from hidden lines.
fn split_hidden_segments(text: &str) -> Vec<(bool, String)> {
    let mut segments: Vec<(bool, String)> = Vec::new();

    for line in text.split_inclusive('\n') {
        let indent = line.len() - line.trim_start().len();
        let body = &line[indent..];

        let (hidden, shown) = if body.trim_end() == "#" {
            // A lone `#` is an empty hidden line; keep its line break.
            (true, format!("{}{}", &line[..indent], &body[1..]))
        } else if let Some(rest) = body.strip_prefix("# ") {
            (true, format!("{}{}", &line[..indent], rest))
        } else if let Some(rest) = body.strip_prefix("##") {
            // `## code` shows as `# code`.
            (false, format!("{}#{}", &line[..indent], rest))
        } else {
            (false, line.to_string())
        };

        match segments.last_mut() {
            Some((last_hidden, last_text)) if *last_hidden == hidden => {
                last_text.push_str(&shown);
            }
            _ => segments.push((hidden, shown)),
        }
    }

    segments
}

/// Returns how similar two texts are, from `0.0` (nothing in common)
/// to `1.0` (same words). It compares the sets of lowercase words.
pub fn similarity(a: &str, b: &str) -> f64 {
    let words = |text: &str| -> HashSet<String> {
        text.split_whitespace().map(str::to_lowercase).collect()
    };

    let words_a = words(a);
    let words_b = words(b);

    let union = words_a.union(&words_b).count();
    if union == 0 {
        return 0.0;
    }

    let common = words_a.intersection(&words_b).count();

    common as f64 / union as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_text_is_fully_similar() {
        assert!((similarity("a b c", "a b c") - 1.0).abs() < 1e-9);
    }

    #[test]
    fn one_changed_word_gives_partial_score() {
        // 3 common words out of 5 different words in total: 3 / 5
        let score = similarity("the quick brown fox", "the quick red fox");
        assert!((score - 0.6).abs() < 1e-9);
    }

    #[test]
    fn empty_texts_have_no_similarity() {
        assert!(similarity("", "").abs() < 1e-9);
    }
}

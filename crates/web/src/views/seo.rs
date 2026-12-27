//! Everything search engines and link previews read from `<head>`:
//! title, description, canonical address, Open Graph tags and JSON-LD.

use std::sync::OnceLock;

use maud::{Html, html};
use serde_json::{Value, json};

pub const SITE_NAME: &str = "کتاب زبان برنامه نویسی Rust به فارسی";

/// Search results show about this many characters of a description.
const MAX_DESCRIPTION_CHARS: usize = 155;

/// The public address of the site, such as `https://example.ir`.
/// It never changes while the server runs, so it is set once at start.
static SITE_URL: OnceLock<String> = OnceLock::new();

pub fn init_site_url(url: Option<String>) {
    if let Some(url) = url {
        // A second call would be ignored; `run` calls this only once.
        let _ = SITE_URL.set(url);
    }
}

/// `None` when `PUBLIC_URL` is not set.
pub fn site_url() -> Option<&'static str> {
    SITE_URL.get().map(String::as_str)
}

/// `/projects` -> `https://example.ir/projects`
pub fn absolute_url(path: &str) -> Option<String> {
    site_url().map(|base| format!("{base}{path}"))
}

/// The SEO data of one public page.
pub struct Seo {
    /// Without the site name; `full_title` adds it.
    pub title: String,
    pub description: String,
    /// The one official address of the page, such as `/book/foreword.html`.
    pub path: String,
    /// Open Graph type: `website` or `article`.
    pub og_type: &'static str,
    /// `false` asks search engines not to list this page.
    pub index: bool,
    /// `(name, path)` from the first page down to this one.
    pub breadcrumbs: Vec<(String, String)>,
    /// Structured data (schema.org). The `url` is added automatically.
    pub data: Option<Value>,
}

impl Seo {
    pub(super) fn full_title(&self) -> String {
        if self.title == SITE_NAME {
            self.title.clone()
        } else {
            format!("{} | {SITE_NAME}", self.title)
        }
    }

    /// The tags that go inside `<head>`.
    pub(super) fn head_tags(&self) -> Html {
        let title = self.full_title();
        let url = absolute_url(&self.path);

        html! {
            meta name="description" content=(self.description);
            @if !self.index {
                // Do not list this page, but still follow its links.
                meta name="robots" content="noindex, follow";
            }
            @if let Some(url) = &url {
                link rel="canonical" href=(url);
                meta property="og:url" content=(url);
            }
            meta property="og:type" content=(self.og_type);
            meta property="og:locale" content="fa_IR";
            meta property="og:site_name" content=(SITE_NAME);
            meta property="og:title" content=(title);
            meta property="og:description" content=(self.description);
            meta name="twitter:card" content="summary";

            @if let (Some(data), Some(url)) = (&self.data, &url) {
                (json_ld(with_url(data.clone(), url)))
            }
            @if let Some(list) = self.breadcrumb_data() {
                (json_ld(list))
            }
        }
    }

    fn breadcrumb_data(&self) -> Option<Value> {
        if self.breadcrumbs.is_empty() {
            return None;
        }

        let items = self
            .breadcrumbs
            .iter()
            .enumerate()
            .map(|(i, (name, path))| {
                Some(json!({
                    "@type": "ListItem",
                    "position": i + 1,
                    "name": name,
                    "item": absolute_url(path)?,
                }))
            })
            .collect::<Option<Vec<Value>>>()?;

        Some(json!({
            "@context": "https://schema.org",
            "@type": "BreadcrumbList",
            "itemListElement": items,
        }))
    }
}

fn with_url(mut data: Value, url: &str) -> Value {
    if let Some(object) = data.as_object_mut() {
        object.insert("url".to_string(), Value::from(url));
    }

    data
}

/// A JSON-LD block is data, not code, so the CSP does not block it.
fn json_ld(value: Value) -> Html {
    // `<` is escaped, so a title can never close the script tag.
    let json = value.to_string().replace('<', "\\u003c");

    html! {
        script type="application/ld+json" {
            (Html::from_already_escaped(json))
        }
    }
}

/// Plain text of a rendered block, short enough for a description.
pub fn description_from_html(html: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;

    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }

    // `maud` escapes the text again, so decode it here. `&amp;` goes last.
    let text = text
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#34;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&");

    shorten(&text)
}

/// Joins all white space and cuts at a word boundary.
fn shorten(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");

    let Some((end, _)) = text.char_indices().nth(MAX_DESCRIPTION_CHARS) else {
        return text;
    };

    let cut = &text[..end];
    let cut = cut.rsplit_once(' ').map_or(cut, |(head, _)| head);

    format!("{cut}…")
}

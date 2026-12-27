//! The «in this page» panel: the headings of a chapter or a project.
//! It is shown on the left side; `toc.js` turns it into a drawer on narrow
//! screens and `outline.js` highlights the heading that is being read.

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

/// `None` when there is no heading, so no empty box is drawn.
pub fn outline_panel(items: &[OutlineItem]) -> Option<Html> {
    // The biggest heading of this page gets no indent. A project that starts
    // with `##` would otherwise have empty space before every line.
    let top = items.iter().map(|item| item.level).min()?;

    Some(html! {
        aside class="outline" {
            nav aria-label="عنوان‌های این صفحه" {
                p class="outline-title" { "در این صفحه" }
                ol class="outline-list" {
                    @for item in items {
                        @let depth = item.level - top;
                        @let persian = is_persian(&item.text);
                        li class=(format!("level-{} depth-{depth}", item.level)) {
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
                }
            }
        }
    })
}

/// Has the text any Persian letter? `dir="auto"` is not enough: a Persian
/// heading may start with an English word such as «Rust».
fn is_persian(text: &str) -> bool {
    text.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
}

use maud::{DOCTYPE, Markup, PreEscaped, html};

pub struct IndexItem {
    pub href: String,
    pub title: String,
    pub translated: bool,
}

pub struct RenderedBlock {
    pub html: String,
    pub translated: bool,
    pub translatable: bool,
}

pub struct NavLink {
    pub href: String,
    pub title: String,
}

fn layout(title: &str, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="fa" dir="rtl" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                link rel="stylesheet" href="/static/css/app.css";
            }
            body {
                header class="container" {
                    a href="/" { "کتاب Rust به فارسی" }
                }
                main class="container" { (content) }
            }
        }
    }
}

pub fn index(commit_sha: &str, items: &[IndexItem]) -> Markup {
    layout(
        "کتاب Rust به فارسی",
        html! {
            h1 { "کتاب Rust به فارسی" }
            p class="meta" { "همگام با commit " code { (&commit_sha[..7]) } }
            ol {
                @for item in items {
                    li {
                        a href=(item.href) lang=(if item.translated { "fa" } else { "en" })
                          dir=(if item.translated { "rtl" } else { "ltr" }) { (item.title) }
                    }
                }
            }
        },
    )
}

pub fn chapter(
    title: &str,
    blocks: &[RenderedBlock],
    previous: Option<NavLink>,
    next: Option<NavLink>,
) -> Markup {
    layout(
        title,
        html! {
            article {
                @for block in blocks {
                    @if block.html.is_empty() {
                    } @else if block.translated {
                        div class="fa" dir="rtl" lang="fa" { (PreEscaped(&block.html)) }
                    } @else if block.translatable {
                        div class="untranslated" dir="ltr" lang="en" {
                            span class="badge" dir="rtl" lang="fa" { "هنوز ترجمه نشده" }
                            (PreEscaped(&block.html))
                        }
                    } @else {
                        (PreEscaped(&block.html))
                    }
                }
            }
            nav class="pager" {
                @if let Some(link) = previous {
                    a href=(link.href) { "← " (link.title) }
                }
                @if let Some(link) = next {
                    a href=(link.href) { (link.title) " →" }
                }
            }
        },
    )
}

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
    pub translate_href: Option<String>,
    pub edit_href: Option<String>,
    pub delete_hash: Option<String>,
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
                link rel="stylesheet" href="/static/css/prose.css";
                link rel="stylesheet" href="/static/css/highlight.css";
                link
                    rel="preload"
                    href="/static/fonts/IRANSansX-Regular.woff2"
                    as="font"
                    type="font/woff2"
                    crossorigin="anonymous";
                link
                    rel="preload"
                    href="/static/fonts/IRANSansX-Bold.woff2"
                    as="font"
                    type="font/woff2"
                    crossorigin="anonymous";
                script src="/static/js/code-copy.js" defer {}
                script src="/static/js/callouts.js" defer {}
            }
            body {
                header class="site-header" {
                    div class="container" {
                        a href="/" { "کتاب Rust به فارسی" }
                    }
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
            p class="meta" { "همگام با کامیت " code { (&commit_sha[..7]) } }
            ol class="chapter-list" {
                @for item in items {
                    li class=(if item.translated { "done" } else { "todo" }) {
                        a href=(item.href) {
                            span lang=(if item.translated { "fa" } else { "en" })
                                 dir=(if item.translated { "rtl" } else { "ltr" }) {
                                (item.title)
                            }
                        }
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
    back: &str,
) -> Markup {
    layout(
        title,
        html! {
            article class="prose-content" {
                @for block in blocks {
                    @if block.html.is_empty() {
                    } @else if block.translated {
                        div class="fa block-translated" dir="rtl" lang="fa" {
                            @if block.translatable {
                                div class="block-actions" {
                                    @if let Some(href) = &block.edit_href {
                                        a class="btn-edit"
                                          href=(href)
                                          title="ویرایش ترجمه"
                                          dir="rtl" lang="fa" { "✎" }
                                    }
                                    @if let Some(hash) = &block.delete_hash {
                                        form method="post"
                                             action="/book/translate/delete"
                                             class="inline-form"
                                             onsubmit="return confirm('آیا از حذف این ترجمه مطمئن هستید؟');" {
                                            input type="hidden" name="hash" value=(hash);
                                            input type="hidden" name="back" value=(back);
                                            button type="submit"
                                                   class="btn-delete"
                                                   title="حذف ترجمه"
                                                   dir="rtl" lang="fa" { "🗑" }
                                        }
                                    }
                                }
                            }
                            (PreEscaped(&block.html))
                        }
                    } @else if block.translatable {
                        div class="untranslated" dir="ltr" lang="en" {
                            @if let Some(href) = &block.translate_href {
                                a class="badge" href=(href) dir="rtl" lang="fa" {
                                    "هنوز ترجمه نشده"
                                }
                            } @else {
                                span class="badge" dir="rtl" lang="fa" {
                                    "هنوز ترجمه نشده"
                                }
                            }
                            (PreEscaped(&block.html))
                        }
                    } @else {
                        (PreEscaped(&block.html))
                    }
                }
            }
            nav class="pager" {
                @if let Some(link) = previous {
                    a class="prev" href=(link.href) {
                        "→ " bdi dir="ltr" { (link.title) }
                    }
                }
                @if let Some(link) = next {
                    a class="next" href=(link.href) {
                        bdi dir="ltr" { (link.title) } " ←"
                    }
                }
            }
        },
    )
}

#[derive(Clone, Copy)]
pub enum FormMode {
    New,
    Edit,
}

pub fn translate_form(
    mode: FormMode,
    source: &str,
    body: &str,
    hash: &str,
    back: &str,
    error: Option<&str>,
) -> Markup {
    let (page_title, action, button_label) = match mode {
        FormMode::New => ("ثبت ترجمه", "/book/translate/new", "ثبت"),
        FormMode::Edit => ("ویرایش ترجمه", "/book/translate/edit", "ذخیره تغییرات"),
    };

    layout(
        page_title,
        html! {
            @if let Some(err) = error {
                div class="alert error" { (err) }
            }

            p class="source-label" { "متن اصلی:" }
            pre class="source" dir="ltr" lang="en" { (source) }

            form method="post" action=(action) {
                input type="hidden" name="hash" value=(hash);
                input type="hidden" name="back" value=(back);

                textarea class="translate-box"
                         rows="30" cols="80"
                         autocomplete="off"
                         name="translate-box"
                         placeholder="ترجمه فارسی را اینجا بنویسید..." { (body) }

                div {
                    button type="submit" { (button_label) }
                }
            }

            p { a href=(back) { "→ بازگشت به فصل" } }
        },
    )
}

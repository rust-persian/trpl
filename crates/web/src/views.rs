use crate::queries::Orphan;
use maud::{DOCTYPE, Markup, PreEscaped, html};

const ICON_EDIT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/><path d="m15 5 4 4"/></svg>"#;

const ICON_DELETE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/></svg>"#;

const ICON_CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>"#;

pub struct IndexItem {
    pub href: String,
    pub title: String,
    pub translated: bool,
    pub label: String,
    pub is_sub: bool,
}

pub struct RenderedBlock {
    pub html: String,
    pub translated: bool,
    pub translatable: bool,
    pub translate_href: Option<String>,
    pub edit_href: Option<String>,
    pub delete_hash: Option<String>,
    pub reviewed: bool,
    pub status_hash: Option<String>,
}

pub struct NavLink {
    pub href: String,
    pub title: String,
    pub translated: bool,
}

pub struct DraftNote {
    pub old_source: String,
    pub percent_label: String,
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
                script src="/static/js/confirm.js" defer {}
                script src="/static/js/edit-mode.js" defer {}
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

pub fn index(
    commit_sha: &str,
    committed_at: Option<&str>,
    progress_label: &str,
    percent: u32,
    items: &[IndexItem],
) -> Markup {
    layout(
        "کتاب Rust به فارسی",
        html! {
            h1 { "کتاب زبان برنامه نویسی Rust به فارسی" }
            p class="meta" {
                "همگام با کامیت " code { (&commit_sha[..7]) }
                @if let Some(date) = committed_at {
                    " " bdi dir="ltr" { "(" (date) ")" }
                }
            }
            p class="meta" {
                "منبع اصلی: "
                a href="https://github.com/rust-lang/book" { "TRPL (The Rust Programming Language)" }
            }
            p class="meta" { "ترجمه: هوش مصنوعی" }
            p class="meta" {
                "ویراستاری: "
                a href="https://github.com/ashereshteh" { "امیرحسین عمادی" }
            }
            div class="progress" {
                p class="progress-label" { (progress_label) }
                div class="progress-track" {
                    div class="progress-bar" style=(format!("width: {percent}%")) {}
                }
            }
            ol class="chapter-list" {
                @for item in items {
                    @let class = format!(
                        "{} {}",
                        if item.translated { "done" } else { "todo" },
                        if item.is_sub { "sub" } else { "top" },
                    );
                    li class=(class) {
                        a href=(item.href) {
                            span class="chapter-label" { (item.label) }
                            span class="chapter-title"
                                 lang=(if item.translated { "fa" } else { "en" })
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
                        div class=(format!("fa block-translated {}", if block.reviewed { "is-reviewed" } else { "is-draft" })) dir="rtl" lang="fa" {                            @if block.translatable {
                                div class="block-actions" {
                                    @if let Some(hash) = &block.status_hash {
                                        form method="post"
                                             action="/book/translate/status"
                                             class="inline-form" {
                                            input type="hidden" name="hash" value=(hash);
                                            input type="hidden" name="back" value=(back);
                                            input type="hidden" name="status"
                                                  value=(if block.reviewed { "draft" } else { "reviewed" });
                                            button type="submit"
                                                   class="btn-status"
                                                   title=(if block.reviewed { "بازگشت به پیش‌نویس" } else { "تأیید بازبینی" })
                                                   aria-label=(if block.reviewed { "بازگشت به پیش‌نویس" } else { "تأیید بازبینی" }) {
                                                (PreEscaped(ICON_CHECK))
                                            }
                                        }
                                    }
                                    @if let Some(href) = &block.edit_href {
                                        a class="btn-edit"
                                          href=(href)
                                          title="ویرایش ترجمه"
                                          aria-label="ویرایش ترجمه" {
                                            (PreEscaped(ICON_EDIT))
                                        }
                                    }
                                    @if let Some(hash) = &block.delete_hash {
                                        form method="post"
                                             action="/book/translate/delete"
                                             class="inline-form"
                                             data-confirm="آیا از حذف این ترجمه مطمئن هستید؟" {
                                            input type="hidden" name="hash" value=(hash);
                                            input type="hidden" name="back" value=(back);
                                            button type="submit"
                                                   class="btn-delete"
                                                   title="حذف ترجمه"
                                                   aria-label="حذف ترجمه" {
                                                (PreEscaped(ICON_DELETE))
                                            }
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
                        "→ "
                        bdi dir=(if link.translated { "rtl" } else { "ltr" })
                            lang=(if link.translated { "fa" } else { "en" }) {
                            (link.title)
                        }
                    }
                }
                @if let Some(link) = next {
                    a class="next" href=(link.href) {
                        bdi dir=(if link.translated { "rtl" } else { "ltr" })
                            lang=(if link.translated { "fa" } else { "en" }) {
                            (link.title)
                        }
                        " ←"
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
    draft: Option<DraftNote>,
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

            @if let Some(note) = &draft {
                div class="alert warning" {
                    "متن اصلی این بخش نسبت به نسخه‌ی قبل تغییر کرده است. "
                    "ترجمه‌ی نسخه‌ی قبلی (شباهت " (note.percent_label) "٪) "
                    "به‌عنوان پیش‌نویس در کادر قرار گرفت؛ حتماً آن را بازبینی کنید."
                }
                details {
                    summary { "نمایش متن انگلیسی قدیمی" }
                    pre class="source" dir="ltr" lang="en" { (note.old_source) }
                }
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

pub fn orphans(items: &[Orphan]) -> Markup {
    layout(
        "ترجمه‌های یتیم",
        html! {
            h1 { "ترجمه‌های یتیم" }
            p class="meta" {
                "ترجمه‌هایی که بلوک اصلی‌شان در آخرین نسخه نیست "
                "(متن اصلی تغییر کرده یا حذف شده)."
            }

            @if items.is_empty() {
                p { "ترجمه‌ی یتیمی وجود ندارد." }
            }

            @for item in items {
                div class="orphan" {
                    @if let Some(source) = &item.old_source {
                        pre class="source" dir="ltr" lang="en" { (source) }
                    } @else {
                        p class="meta" { "متن اصلی این ترجمه در دیتابیس پیدا نشد." }
                    }

                    div class="orphan-body" dir="rtl" lang="fa" { (item.body) }

                    form method="post"
                         action="/book/translate/orphans/delete"
                         data-confirm="آیا از حذف این ترجمه مطمئن هستید؟" {
                        input type="hidden" name="hash" value=(item.hash);
                        button type="submit" { "حذف" }
                    }
                }
            }

            p { a href="/" { "→ بازگشت به صفحه اول" } }
        },
    )
}

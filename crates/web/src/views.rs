use crate::queries::Orphan;
use book_core::{LICENSE_APACHE_URL, LICENSE_MIT_URL, UPSTREAM_REPO};
use maud::{DOCTYPE, Markup, PreEscaped, html};

const ICON_EDIT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/><path d="m15 5 4 4"/></svg>"#;

const ICON_DELETE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/></svg>"#;

const ICON_CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>"#;

const ICON_COPY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>"#;

const ICON_ARROW_UP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m5 12 7-7 7 7"/><path d="M12 19V5"/></svg>"#;

const ICON_ARROW_DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 5v14"/><path d="m19 12-7 7-7-7"/></svg>"#;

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

pub struct UserRow {
    pub id: i32,
    pub email: String,
    pub is_admin: bool,
    pub created_at: String,
    pub is_self: bool,
}

/// One card of the "drafts to review" page.
pub struct DraftRow {
    pub hash: String,
    pub body: String,
    pub source: String,
    /// Chapter number label such as «۴.۱».
    pub label: String,
    pub chapter_href: String,
    pub edit_href: String,
}

/// `admin` is true only for a logged-in admin (and for the admin pages).
/// Everything that is for admins is wrapped in `@if admin`, so for visitors
/// it is not in the HTML at all.
fn layout(title: &str, admin: bool, content: Markup) -> Markup {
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
                link rel="stylesheet" href="/static/css/admin.css";
                link rel="stylesheet" href="/static/css/extras.css";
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
                script src="/static/js/scroll-fab.js" defer {}
                script src="/static/js/links.js" defer {}
                @if admin {
                    script src="/static/js/edit-mode.js" defer {}
                    script src="/static/js/copy-source.js" defer {}
                }
            }
            body {
                header class="site-header" {
                    div class="container" {
                        a href="/" { "کتاب Rust به فارسی" }
                        @if admin {
                            nav class="admin-nav" {
                                a href="/admin" { "پنل مدیریت" }
                                form method="post" action="/admin/logout" class="inline-form" {
                                    button type="submit" class="link-button" { "خروج" }
                                }
                            }
                        }
                    }
                }
                main class="container" { (content) }

                // Credit and license of the original book (MIT or Apache-2.0).
                footer class="site-footer container" {
                    p {
                        "متن اصلی کتاب © "
                        a href=(UPSTREAM_REPO) target="_blank" rel="noopener noreferrer" {
                            bdi dir="ltr" { "The Rust Project Developers" }
                        }
                        "، تحت مجوز "
                        a href=(LICENSE_MIT_URL) target="_blank" rel="noopener noreferrer" {
                            bdi dir="ltr" { "MIT" }
                        }
                        " یا "
                        a href=(LICENSE_APACHE_URL) target="_blank" rel="noopener noreferrer" {
                            bdi dir="ltr" { "Apache-2.0" }
                        }
                        ". این ترجمه غیررسمی است."
                    }
                }

                // Floating "go to top / bottom" buttons. `scroll-fab.js` shows
                // them only on long pages.
                div class="fab-group" {
                    button type="button" class="fab" id="fab-top" hidden
                           title="رفتن به بالای صفحه"
                           aria-label="رفتن به بالای صفحه" {
                        (PreEscaped(ICON_ARROW_UP))
                    }
                    button type="button" class="fab" id="fab-bottom" hidden
                           title="رفتن به پایین صفحه"
                           aria-label="رفتن به پایین صفحه" {
                        (PreEscaped(ICON_ARROW_DOWN))
                    }
                }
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
    admin: bool,
) -> Markup {
    // `get` never panics, even if the value is shorter than 7 bytes.
    let short_sha = commit_sha.get(..7).unwrap_or(commit_sha);
    // A commit URL works for any commit, whatever branch it is on.
    let commit_url = format!("{UPSTREAM_REPO}/commit/{commit_sha}");

    // `committed_at` looks like `25/11/2026 - 19:57` (see `render_index` in
    // routes.rs). Split it into the date and the time. If the separator is
    // ever missing, the whole text is shown as the date.
    let commit_parts = committed_at.map(|text| match text.split_once(" - ") {
        Some((day, time)) => (day, Some(time)),
        None => (text, None),
    });

    layout(
        "کتاب Rust به فارسی",
        admin,
        html! {
            h1 { "کتاب زبان برنامه نویسی Rust به فارسی" }

            dl class="book-info" {
                dt { "منبع اصلی" }
                dd {
                    a href=(UPSTREAM_REPO) target="_blank" rel="noopener noreferrer" {
                        "TRPL (The Rust Programming Language)"
                    }
                }

                dt { "همگام با کامیت" }
                dd {
                    a href=(commit_url)
                      target="_blank"
                      rel="noopener noreferrer"
                      title="مشاهده‌ی این کامیت در GitHub" {
                        code { (short_sha) }
                    }
                    @if let Some((day, time)) = commit_parts {
                        // Reading order (right to left): date, UTC, time.
                        // Every part is its own left-to-right box, so the
                        // digits inside never get reordered.
                        " ("
                        span class="ltr-part" { (day) }
                        " "
                        span class="ltr-part" { "UTC" }
                        @if let Some(time) = time {
                            " - "
                            span class="ltr-part" { (time) }
                        }
                        ")"
                    }
                }

                dt { "ترجمه‌ی اولیه" }
                dd { "هوش مصنوعی" }

                dt { "بازبینی و ویراستاری" }
                dd {
                    a href="https://github.com/ashereshteh" target="_blank" rel="noopener noreferrer" {
                        "امیرحسین عمادی"
                    }
                }
            }

            div class="progress" {
                p class="progress-label" { (progress_label) }
                div class="progress-track"
                    role="progressbar"
                    aria-label="پیشرفت ترجمه"
                    aria-valuemin="0"
                    aria-valuemax="100"
                    aria-valuenow=(percent) {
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
    admin: bool,
) -> Markup {
    layout(
        title,
        admin,
        html! {
            article class="prose-content" {
                @for block in blocks {
                    @if block.html.is_empty() {
                    } @else if block.translated {
                        @if admin {
                            // Admin: status color + the action buttons.
                            div class=(format!("fa block-translated {}", if block.reviewed { "is-reviewed" } else { "is-draft" })) dir="rtl" lang="fa" {
                                @if block.translatable {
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
                        } @else {
                            // Visitor: just the Persian text. No class that draws a status bar.
                            div class="fa" dir="rtl" lang="fa" {
                                (PreEscaped(&block.html))
                            }
                        }
                    } @else if block.translatable {
                        @if admin {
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
                            // Visitor: the English original, without any badge or dashed border.
                            div class="original" dir="ltr" lang="en" {
                                (PreEscaped(&block.html))
                            }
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
        true,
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

            div class="source-head" {
                p class="source-label" { "متن اصلی:" }
                button type="button"
                       class="copy-source"
                       data-copy-target="source-text"
                       title="کپی متن اصلی در کلیپ‌بورد"
                       aria-label="کپی متن اصلی در کلیپ‌بورد" {
                    (PreEscaped(ICON_COPY))
                    span class="copy-label" { "کپی متن اصلی" }
                }
            }
            pre class="source" id="source-text" dir="ltr" lang="en" { (source) }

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

            p {
                a href=(back) {
                    @if back == "/admin/drafts" {
                        "→ بازگشت به فهرست پیش‌نویس‌ها"
                    } @else {
                        "→ بازگشت به فصل"
                    }
                }
            }
        },
    )
}

// ---------- login ----------

pub fn login(error: Option<&str>) -> Markup {
    layout(
        "ورود مدیر",
        false,
        html! {
            h1 { "ورود مدیر" }

            @if let Some(err) = error {
                div class="alert error" { (err) }
            }

            form method="post" action="/admin/login" class="admin-form" {
                label {
                    "ایمیل"
                    input type="email" name="email" required autocomplete="username" dir="ltr";
                }
                label {
                    "رمز عبور"
                    input type="password" name="password" required autocomplete="current-password" dir="ltr";
                }
                div {
                    button type="submit" { "ورود" }
                }
            }

            p { a href="/" { "→ بازگشت به کتاب" } }
        },
    )
}

// ---------- admin panel ----------

pub fn admin_dashboard(email: &str, draft_count: usize) -> Markup {
    layout(
        "پنل مدیریت",
        true,
        html! {
            h1 { "پنل مدیریت" }
            p class="meta" { "وارد شده با: " bdi dir="ltr" { (email) } }

            div class="admin-cards" {
                a href="/admin/drafts" { "ترجمه‌های پیش‌نویس (" (draft_count) ")" }
                a href="/admin/users" { "مدیریت کاربران" }
                a href="/admin/orphans" { "ترجمه‌های یتیم" }
                a href="/" { "مشاهده‌ی کتاب" }
            }
        },
    )
}

pub fn drafts(rows: &[DraftRow]) -> Markup {
    layout(
        "ترجمه‌های پیش‌نویس",
        true,
        html! {
            h1 { "ترجمه‌های پیش‌نویس" }
            p class="meta" {
                "ترجمه‌هایی که هنوز بازبینی نشده‌اند، به ترتیب کتاب. "
                "تعداد: " (rows.len())
            }

            @if rows.is_empty() {
                p { "همه‌ی ترجمه‌ها بازبینی شده‌اند. 🎉" }
            }

            @for row in rows {
                div class="draft" {
                    div class="draft-head" {
                        a class="draft-chapter" href=(row.chapter_href) {
                            span class="chapter-label" { (row.label) }
                            "مشاهده در فصل"
                        }
                    }

                    pre class="source" dir="ltr" lang="en" { (row.source) }
                    div class="draft-body" dir="rtl" lang="fa" { (row.body) }

                    div class="draft-actions" {
                        form method="post" action="/admin/drafts/review" class="inline-form" {
                            input type="hidden" name="hash" value=(row.hash);
                            button type="submit" class="btn-ok" { "تأیید بازبینی" }
                        }
                        a class="btn-outline" href=(row.edit_href) { "ویرایش" }
                    }
                }
            }

            p { a href="/admin" { "→ بازگشت به پنل" } }
        },
    )
}

pub fn users(rows: &[UserRow], error: Option<&str>) -> Markup {
    layout(
        "مدیریت کاربران",
        true,
        html! {
            h1 { "مدیریت کاربران" }

            @if let Some(err) = error {
                div class="alert error" { (err) }
            }

            div class="table-wrap" {
                table class="admin-table" {
                    thead {
                        tr {
                            th { "ایمیل" }
                            th { "نقش" }
                            th { "تاریخ ساخت" }
                            th { "عملیات" }
                        }
                    }
                    tbody {
                        @for row in rows {
                            tr {
                                td { bdi dir="ltr" { (row.email) } }
                                td { @if row.is_admin { "مدیر" } @else { "کاربر" } }
                                td { bdi dir="ltr" { (row.created_at) } }
                                td {
                                    @if row.is_self {
                                        span class="meta" { "(شما)" }
                                    } @else {
                                        form method="post"
                                             action="/admin/users/delete"
                                             class="inline-form"
                                             data-confirm="آیا از حذف این کاربر مطمئن هستید؟" {
                                            input type="hidden" name="id" value=(row.id);
                                            button type="submit" class="btn-danger" { "حذف" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            h2 { "افزودن کاربر" }
            form method="post" action="/admin/users/new" class="admin-form" {
                label {
                    "ایمیل"
                    input type="email" name="email" required autocomplete="off" dir="ltr";
                }
                label {
                    "رمز عبور (حداقل ۱۲ کاراکتر)"
                    input type="password" name="password" required minlength="12" autocomplete="new-password" dir="ltr";
                }
                label class="check" {
                    input type="checkbox" name="is_admin" checked;
                    "دسترسی مدیر"
                }
                div {
                    button type="submit" { "افزودن" }
                }
            }

            p { a href="/admin" { "→ بازگشت به پنل" } }
        },
    )
}

pub fn orphans(items: &[Orphan]) -> Markup {
    layout(
        "ترجمه‌های یتیم",
        true,
        html! {
            h1 { "ترجمه‌های یتیم" }
            p class="meta" {
                "ترجمه‌هایی که بلوک اصلی‌شان در آخرین نسخه نیست "
                "(متن اصلی تغییر کرده یا حذف شده)."
            }

            @if items.is_empty() {
                p { "ترجمه‌ی یتیمی وجود ندارد." }
            } @else {
                div class="admin-actions" {
                    form method="post"
                         action="/admin/orphans/delete-all"
                         class="inline-form"
                         data-confirm="همه‌ی ترجمه‌های یتیم حذف می‌شوند. مطمئن هستید؟" {
                        button type="submit" class="btn-danger" {
                            "حذف همه (" (items.len()) ")"
                        }
                    }
                }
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
                         action="/admin/orphans/delete"
                         data-confirm="آیا از حذف این ترجمه مطمئن هستید؟" {
                        input type="hidden" name="hash" value=(item.hash);
                        button type="submit" { "حذف" }
                    }
                }
            }

            p { a href="/admin" { "→ بازگشت به پنل" } }
        },
    )
}

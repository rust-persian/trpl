use book_core::UPSTREAM_REPO;
use maud::{Html, html};
use serde_json::json;

use super::{
    contributors::{Contributor, contributor_list},
    icons,
    layout::{Viewer, layout_public, layout_with_panels},
    markers::{has_label, marker_classes},
    outline::{OutlineItem, outline_panel},
    seo::{SITE_NAME, Seo},
};
use crate::routes::text::persian_digits;

pub struct IndexItem {
    pub href: String,
    pub title: String,
    pub translated: bool,
    pub label: String,
    pub is_sub: bool,
    /// The badges of the index page. `None`: no badge.
    pub progress: Option<ItemProgress>,
}

/// Whole percents (0 to 100) of one chapter.
pub struct ItemProgress {
    pub translated: u32,
    pub reviewed: u32,
}

pub struct RenderedBlock {
    /// Hash of the block. It gives the block its anchor (`b-<hash>`).
    pub hash: String,
    pub html: String,
    pub translated: bool,
    pub translatable: bool,
    /// "Translate this block": the form of the admin, or the suggestion form.
    pub translate_href: Option<String>,
    /// "Edit this translation": the same two cases.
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

/// The `id` of a translatable block. After saving a translation the browser
/// jumps to `#b-<hash>`, so the user lands on the same block.
fn anchor_id(block: &RenderedBlock) -> Option<String> {
    block.translatable.then(|| format!("b-{}", block.hash))
}

// ---------- the index page ----------

pub fn index(
    commit_sha: &str,
    committed_at: Option<&str>,
    progress_label: &str,
    percent: u32,
    items: &[IndexItem],
    contributors: &[Contributor],
    viewer: Viewer,
) -> Html {
    let seo = Seo {
        title: SITE_NAME.to_string(),
        description: "ترجمه‌ی فارسی و رایگان کتاب رسمی زبان برنامه‌نویسی Rust (The Rust Programming Language)، همگام با نسخه‌ی اصلی، همراه با پروژه‌های تمرینی.".to_string(),
        path: "/".to_string(),
        og_type: "website",
        index: true,
        breadcrumbs: Vec::new(),
        data: Some(json!({
            "@context": "https://schema.org",
            "@type": "Book",
            "name": SITE_NAME,
            "inLanguage": "fa",
            "isAccessibleForFree": true,
            "translationOfWork": {
                "@type": "Book",
                "name": "The Rust Programming Language",
                "inLanguage": "en",
                "url": "https://doc.rust-lang.org/book/",
            },
        })),
    };

    layout_public(
        &seo,
        viewer,
        html! {
            h1 { "کتاب زبان برنامه نویسی Rust به فارسی" }
            (book_info(commit_sha, committed_at, contributors))
            (progress_bar(progress_label, percent))
            (chapter_list(items))
        },
    )
}

fn book_info(commit_sha: &str, committed_at: Option<&str>, contributors: &[Contributor]) -> Html {
    // `get` never panics, even if the value is shorter than 7 bytes.
    let short_sha = commit_sha.get(..7).unwrap_or(commit_sha);
    // A commit URL works for any commit, whatever branch it is on.
    let commit_url = format!("{UPSTREAM_REPO}/commit/{commit_sha}");

    // `committed_at` looks like `25/11/2026 - 19:57` (see `render_index` in
    // routes/reader.rs). Split it into the date and the time. If the
    // separator is ever missing, the whole text is shown as the date.
    let commit_parts = committed_at.map(|text| match text.split_once(" - ") {
        Some((day, time)) => (day, Some(time)),
        None => (text, None),
    });

    html! {
        p class="meta" {
                "مرجع اصلی یادگیری زبان Rust که توسط Steve Klabnik ، Carol Nichols ، Chris Krycho و جمعی از مشارکت کنندگان جامعه آن تهیه و تدوین شده است."
        }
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
                    @if let Some(time) = time {
                        " ، ساعت "
                        span class="ltr-part" { (time) }
                    }
                    ")"
                }
            }

            dt { "مشارکت کنندگان" }
            dd { (contributor_list(contributors)) }
        }
    }
}

fn progress_bar(label: &str, percent: u32) -> Html {
    html! {
        div class="progress" {
            p class="progress-label" { (label) }
            div class="progress-track"
                role="progressbar"
                aria-label="پیشرفت ترجمه"
                aria-valuemin="0"
                aria-valuemax="100"
                aria-valuenow=(percent) {
                div class="progress-bar" style=(format!("width: {percent}%")) {}
            }
        }
    }
}

fn chapter_list(items: &[IndexItem]) -> Html {
    html! {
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
                        @if let Some(progress) = &item.progress {
                            span class="chapter-badges" {
                                (progress_badge("is-translated", progress.translated, "ترجمه‌شده"))
                                (progress_badge("is-reviewed", progress.reviewed, "بازبینی‌شده"))
                            }
                        }
                    }
                }
            }
        }
    }
}

/// «۱۲٪ ترجمه‌شده», with a small ring that is filled as much as the percent.
fn progress_badge(kind: &str, percent: u32, text: &str) -> Html {
    let state = match percent {
        0 => " is-empty",
        100 => " is-full",
        _ => "",
    };
    let class = format!("chapter-badge {kind}{state}");

    html! {
        span class=(class) {
            span class="badge-ring" style=(format!("--p: {percent}%")) aria-hidden="true" {}
            (persian_digits(u64::from(percent))) "٪ " (text)
        }
    }
}

// ---------- a chapter page ----------

pub fn chapter(
    seo: &Seo,
    blocks: &[RenderedBlock],
    // (previous, next)
    neighbours: (Option<NavLink>, Option<NavLink>),
    toc: &[IndexItem],
    outline: &[OutlineItem],
    back: &str,
    viewer: Viewer,
) -> Html {
    layout_with_panels(
        seo,
        viewer,
        Some(sidebar(toc, back)),
        outline_panel(outline),
        html! {
            article class="prose-content" {
                @for block in blocks {
                    (block_view(block, back, viewer))
                }
            }
            (pager(neighbours.0, neighbours.1))
        },
    )
}

/// The side menu: every chapter of the book, subchapters indented.
/// The chapter we are reading (`current_href`) is highlighted.
fn sidebar(items: &[IndexItem], current_href: &str) -> Html {
    html! {
        aside class="toc" {
            nav aria-label="فهرست فصل‌ها" {
                ol class="toc-list" {
                    @for item in items {
                        @let current = item.href == current_href;
                        @let class = format!(
                            "{} {}{}",
                            if item.translated { "done" } else { "todo" },
                            if item.is_sub { "sub" } else { "top" },
                            if current { " current" } else { "" },
                        );
                        li class=(class) {
                            a href=(item.href) aria-current=[current.then_some("page")] {
                                span class="toc-label" { (item.label) }
                                span class="toc-title"
                                     lang=(if item.translated { "fa" } else { "en" })
                                     dir=(if item.translated { "rtl" } else { "ltr" }) {
                                    (item.title)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One block of the chapter. There are four cases:
/// empty, translated, not translated but translatable, and "other" (code, …).
fn block_view(block: &RenderedBlock, back: &str, viewer: Viewer) -> Html {
    html! {
        @if block.html.is_empty() {
        } @else if block.translated {
            @if viewer.is_staff() {
                (admin_translated(block, back))
            } @else if viewer.is_member() {
                (contributor_translated(block))
            } @else {
                // Visitor: just the Persian text. No class that draws a status bar.
                div class={ "fa " (marker_classes(&block.html)) }
                    id=[anchor_id(block)] dir="rtl" lang="fa" {
                    (Html::from_already_escaped(block.html.clone()))
                }
            }
        } @else if block.translatable {
            (untranslated(block, viewer.is_member()))
        } @else if has_label(&block.html) {
            // A file name or caption: it must stay close to the next block.
            div class="has-label" {
                (Html::from_already_escaped(block.html.clone()))
            }
        } @else {
            (Html::from_already_escaped(block.html.clone()))
        }
    }
}

/// Admin: status color + the action buttons.
fn admin_translated(block: &RenderedBlock, back: &str) -> Html {
    let class = format!(
        "fa block-translated {} {}",
        if block.reviewed {
            "is-reviewed"
        } else {
            "is-draft"
        },
        marker_classes(&block.html)
    );

    html! {
        div class=(class) id=[anchor_id(block)] dir="rtl" lang="fa" {
            @if block.translatable {
                div class="block-actions-rail" {
                    (block_actions(block, back))
                }
            }
            (Html::from_already_escaped(block.html.clone()))
        }
    }
}

/// Contributor: no status color (it is not public information) and a
/// single button, "suggest an edit".
fn contributor_translated(block: &RenderedBlock) -> Html {
    html! {
        div class={ "fa block-translated " (marker_classes(&block.html)) }
            id=[anchor_id(block)] dir="rtl" lang="fa" {
            @if let Some(href) = &block.edit_href {
                // The rail is as tall as the block, so the button can stick
                // below the header while a long block is being read.
                div class="block-actions-rail" {
                    div class="block-actions" {
                        a class="btn-edit"
                          href=(href)
                          title="پیشنهاد ویرایش ترجمه"
                          aria-label="پیشنهاد ویرایش ترجمه" {
                            (Html::from_already_escaped(icons::EDIT.to_string()))
                        }
                    }
                }
            }
            (Html::from_already_escaped(block.html.clone()))
        }
    }
}

fn block_actions(block: &RenderedBlock, back: &str) -> Html {
    let status_title = if block.reviewed {
        "بازگشت به پیش‌نویس"
    } else {
        "تأیید بازبینی"
    };
    let next_status = if block.reviewed { "draft" } else { "reviewed" };

    html! {
        div class="block-actions" {
            @if let Some(hash) = &block.status_hash {
                form method="post"
                     action="/book/translate/status"
                     class="inline-form" {
                    input type="hidden" name="hash" value=(hash);
                    input type="hidden" name="back" value=(back);
                    input type="hidden" name="status" value=(next_status);
                    button type="submit"
                           class="btn-status"
                           title=(status_title)
                           aria-label=(status_title) {
                        (Html::from_already_escaped(icons::CHECK.to_string()))
                    }
                }
            }
            @if let Some(href) = &block.edit_href {
                a class="btn-edit"
                  href=(href)
                  title="ویرایش ترجمه"
                  aria-label="ویرایش ترجمه" {
                    (Html::from_already_escaped(icons::EDIT.to_string()))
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
                        (Html::from_already_escaped(icons::DELETE.to_string()))
                    }
                }
            }
        }
    }
}

/// A block without a translation. A logged-in user (staff or contributor)
/// sees the badge, which links to the right form; a visitor sees only the
/// English original.
fn untranslated(block: &RenderedBlock, member: bool) -> Html {
    html! {
        @if member {
            div class={ "untranslated " (marker_classes(&block.html)) }
                id=[anchor_id(block)] dir="ltr" lang="en" {
                @if let Some(href) = &block.translate_href {
                    a class="badge" href=(href) dir="rtl" lang="fa" {
                        "هنوز ترجمه نشده"
                    }
                } @else {
                    span class="badge" dir="rtl" lang="fa" {
                        "هنوز ترجمه نشده"
                    }
                }
                (Html::from_already_escaped(block.html.clone()))
            }
        } @else {
            // Visitor: the English original, without any badge or dashed border.
            div class={ "original " (marker_classes(&block.html)) }
                id=[anchor_id(block)] dir="ltr" lang="en" {
                (Html::from_already_escaped(block.html.clone()))
            }
        }
    }
}

fn pager(previous: Option<NavLink>, next: Option<NavLink>) -> Html {
    html! {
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
    }
}

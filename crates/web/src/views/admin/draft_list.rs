use maud::{Html, html};

use crate::views::{layout::layout, page_label};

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

/// One page of the list.
pub struct DraftList {
    pub rows: Vec<DraftRow>,
    /// All drafts, not only the ones of this page.
    pub total: usize,
    pub page: usize,
    pub total_pages: usize,
}

pub fn drafts(list: &DraftList) -> Html {
    let rows = &list.rows;

    layout(
        "ترجمه‌های پیش‌نویس",
        true,
        html! {
            h1 { "ترجمه‌های پیش‌نویس" }
            p class="meta" {
                "ترجمه‌هایی که هنوز بازبینی نشده‌اند، به ترتیب کتاب. "
                "تعداد: " (list.total)
            }

            @if rows.is_empty() {
                p { "همه‌ی ترجمه‌ها بازبینی شده‌اند. 🎉" }
            }

            @for row in rows {
                div class="draft" id=(format!("d-{}", row.hash)) {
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
                            input type="hidden" name="page" value=(list.page);
                            button type="submit" class="btn-ok" { "تأیید بازبینی" }
                        }
                        a class="btn-outline" href=(row.edit_href) { "ویرایش" }
                    }
                }
            }

            @if list.total_pages > 1 {
                (pager(list.page, list.total_pages))
            }

            p { a href="/admin" { "→ بازگشت به پنل" } }
        },
    )
}

/// «قبلی / صفحه‌ی ۲ از ۹ / بعدی», with the look of the project pager.
fn pager(page: usize, total: usize) -> Html {
    let step = |target: usize, enabled: bool, text: &str| {
        html! {
            @if enabled {
                a class="jump-step" href=(format!("/admin/drafts?page={target}")) { (text) }
            } @else {
                span class="jump-step is-disabled" aria-hidden="true" { (text) }
            }
        }
    };

    html! {
        nav class="page-jump" aria-label="صفحه‌بندی پیش‌نویس‌ها" {
            div class="jump-row" {
                (step(page.saturating_sub(1), page > 1, "→ قبلی"))
                span { (page_label(page, total)) }
                (step(page + 1, page < total, "بعدی ←"))
            }
        }
    }
}

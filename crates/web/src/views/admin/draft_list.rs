use maud::{Markup, html};

use crate::views::layout::layout;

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

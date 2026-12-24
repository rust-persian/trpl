use maud::{Html, html};

use crate::views::layout::layout;

pub struct SuggestionRow {
    pub id: i32,
    /// Display name of the author (`@login`), or "—" if the account is gone.
    pub author: String,
    pub author_login: Option<String>,
    pub when: String,
    /// The English text of the block in the current book version.
    /// `None` means the block no longer exists (the book changed).
    pub source: Option<String>,
    /// The Persian text that is in the book now, if any.
    pub current: Option<String>,
    pub body: String,
    /// The reason why "approve" is not possible, if it is not.
    pub approve_block: Option<&'static str>,
}

pub fn review_suggestions(rows: &[SuggestionRow], error: Option<&str>) -> Html {
    layout(
        "پیشنهادهای در انتظار",
        true,
        html! {
            h1 { "پیشنهادهای در انتظار بازبینی" }

            p class="meta" {
                "با «تأیید»، متن پیشنهادی به‌عنوان ترجمه‌ی بازبینی‌شده در کتاب قرار می‌گیرد "
                "و نویسنده و بازبین ثبت می‌شوند. برای «رد»، نوشتن دلیل لازم است."
            }

            @if let Some(err) = error {
                div class="alert error" { (err) }
            }

            @if rows.is_empty() {
                p class="meta" { "پیشنهادی در انتظار نیست." }
            } @else {
                div class="suggestion-list" {
                    @for row in rows {
                        @let can_approve = row.approve_block.is_none();
                        @let lines = row.body.lines().count().clamp(3, 14) + 1;

                        article class="suggestion-card status-pending" {
                            div class="suggestion-head" {
                                span {
                                    "از "
                                    @if let Some(login) = &row.author_login {
                                        a href=(format!("https://github.com/{login}"))
                                          target="_blank"
                                          rel="noopener noreferrer" {
                                            bdi dir="ltr" { "@" (login) }
                                        }
                                    } @else {
                                        bdi dir="ltr" { (row.author) }
                                    }
                                }
                                span class="meta" { bdi dir="ltr" { (row.when) } }
                            }

                            @if let Some(source) = &row.source {
                                details {
                                    summary { "متن اصلی" }
                                    pre class="source" dir="ltr" lang="en" { (source) }
                                }
                            } @else {
                                p class="meta" {
                                    "این بخش در نسخه‌ی فعلی کتاب وجود ندارد (متن اصلی تغییر کرده)."
                                }
                            }

                            @if let Some(current) = &row.current {
                                p class="panel-title" { "ترجمه‌ی فعلی کتاب" }
                                div class="suggestion-text" dir="rtl" lang="fa" { (current) }
                            }

                            form method="post" class="review-form" {
                                input type="hidden" name="id" value=(row.id);

                                @if can_approve {
                                    label class="panel-title" for=(format!("body-{}", row.id)) {
                                        "ترجمه‌ی پیشنهادی (قبل از تایید می‌توانید ویرایش کنید)"
                                    }
                                    textarea class="edit-box"
                                             id=(format!("body-{}", row.id))
                                             name="body"
                                             rows=(lines)
                                             dir="rtl"
                                             lang="fa" { (row.body) }
                                    p class="review-hint" {
                                        "اگر متن را تغییر دهید، نسخه‌ی شما منتشر می‌شود. "
                                        "نویسنده همچنان مشارکت‌کننده می‌ماند و شما به‌عنوان "
                                        "ویراستار در مخزن ثبت می‌شوید."
                                    }
                                } @else {
                                    p class="panel-title" { "ترجمه‌ی پیشنهادی" }
                                    div class="suggestion-text" dir="rtl" lang="fa" { (row.body) }
                                }

                                label for=(format!("note-{}", row.id)) {
                                    "یادداشت بازبین (برای رد کردن الزامی است)"
                                }
                                textarea id=(format!("note-{}", row.id))
                                         name="note"
                                         rows="2"
                                         dir="rtl"
                                         lang="fa" {}

                                @if let Some(reason) = row.approve_block {
                                    p class="meta" { (reason) }
                                }

                                div class="review-actions" {
                                    @if can_approve {
                                        button type="submit"
                                               formaction="/admin/suggestions/approve"
                                               class="btn-approve" {
                                            "✓ تأیید و انتشار"
                                        }
                                    }
                                    button type="submit"
                                           formaction="/admin/suggestions/reject"
                                           class="btn-reject" {
                                        "✕ رد کردن"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            p { a href="/admin" { "→ بازگشت به پنل" } }
        },
    )
}

use maud::{Html, html};

use super::layout::{Viewer, layout_as};

pub struct MySuggestionRow {
    pub id: i32,
    pub status: String,
    pub body: String,
    /// The first words of the text, shown while the row is closed.
    pub preview: String,
    pub created: String,
    pub reviewed: Option<String>,
    pub reviewer: Option<String>,
    pub note: Option<String>,
    pub commit_sha: Option<String>,
}

pub struct MyProjectSuggestionRow {
    pub id: i32,
    pub project_title: String,
    pub status: String,
    pub created: String,
    pub reviewed: Option<String>,
    pub reviewer: Option<String>,
    pub note: Option<String>,
    pub commit_sha: Option<String>,
}

fn status_label(status: &str) -> &'static str {
    match status {
        "approved" => "تأیید و منتشر شد",
        "rejected" => "رد شد",
        _ => "در انتظار بازبینی",
    }
}

/// The review line, the note and the commit: the same under both kinds of card.
fn review_info(
    reviewer: Option<&String>,
    reviewed: Option<&String>,
    note: Option<&String>,
    commit_sha: Option<&String>,
) -> Html {
    html! {
        @if let Some(reviewer) = reviewer {
            p class="meta" {
                "بازبین: " bdi dir="ltr" { (reviewer) }
                @if let Some(when) = reviewed {
                    " — " bdi dir="ltr" { (when) }
                }
            }
        }

        @if let Some(note) = note {
            p class="suggestion-note" { "یادداشت بازبین: " (note) }
        }

        @if let Some(sha) = commit_sha {
            p class="meta" {
                "ثبت‌شده در مخزن با کامیت "
                code { (sha.get(..7).unwrap_or(sha.as_str())) }
            }
        }
    }
}

pub fn my_suggestions(
    viewer: Viewer,
    rows: &[MySuggestionRow],
    project_rows: &[MyProjectSuggestionRow],
    sent: bool,
) -> Html {
    layout_as(
        "پیشنهادهای من",
        viewer,
        html! {
            h1 { "پیشنهادهای من" }

            @if sent {
                div class="alert success" {
                    "پیشنهاد شما ثبت شد و پس از بازبینی بررسی می‌شود."
                }
            }

            @if rows.is_empty() && project_rows.is_empty() {
                p class="meta" {
                    "هنوز پیشنهادی نفرستاده‌اید. در صفحه‌ی هر فصل، روی دکمه‌ی ویرایش کنار هر بند "
                    "(یا روی نشان «هنوز ترجمه نشده») بزنید و ترجمه‌تان را پیشنهاد دهید. "
                    "در صفحه‌ی هر پروژه هم دکمه‌ی «پیشنهاد ویرایش» هست."
                }
            }

            @if !rows.is_empty() {
                h2 { "ترجمه‌ها" }
                div class="suggestion-list" {
                    @for row in rows {
                        article class=(format!("suggestion-card status-{}", row.status)) {
                            div class="suggestion-head" {
                                span class="suggestion-status" { (status_label(&row.status)) }
                                span class="meta" {
                                    "ارسال: " bdi dir="ltr" { (row.created) }
                                }
                            }

                            details {
                                summary { (row.preview) }
                                div class="suggestion-text" dir="rtl" lang="fa" { (row.body) }
                            }

                            (review_info(
                                row.reviewer.as_ref(),
                                row.reviewed.as_ref(),
                                row.note.as_ref(),
                                row.commit_sha.as_ref(),
                            ))

                            @if row.status == "pending" {
                                form method="post"
                                     action="/account/suggestions/withdraw"
                                     class="inline-form"
                                     data-confirm="این پیشنهاد پس گرفته شود؟" {
                                    input type="hidden" name="id" value=(row.id);
                                    button type="submit" class="btn-danger" { "پس‌گرفتن" }
                                }
                            }
                        }
                    }
                }
            }

            @if !project_rows.is_empty() {
                h2 { "پروژه‌ها" }
                div class="suggestion-list" {
                    @for row in project_rows {
                        article class=(format!("suggestion-card status-{}", row.status)) {
                            div class="suggestion-head" {
                                span class="suggestion-status" { (status_label(&row.status)) }
                                span class="meta" {
                                    "ارسال: " bdi dir="ltr" { (row.created) }
                                }
                            }

                            p { "ویرایش پروژه‌ی «" (row.project_title) "»" }

                            (review_info(
                                row.reviewer.as_ref(),
                                row.reviewed.as_ref(),
                                row.note.as_ref(),
                                row.commit_sha.as_ref(),
                            ))

                            @if row.status == "pending" {
                                form method="post"
                                     action="/account/project-suggestions/withdraw"
                                     class="inline-form"
                                     data-confirm="این پیشنهاد پس گرفته شود؟" {
                                    input type="hidden" name="id" value=(row.id);
                                    button type="submit" class="btn-danger" { "پس‌گرفتن" }
                                }
                            }
                        }
                    }
                }
            }

            p { a href="/" { "→ بازگشت به کتاب" } }
        },
    )
}

use maud::{Html, html};

use crate::views::layout::layout;

#[derive(Clone, Copy)]
pub enum DiffKind {
    /// A line that did not change (context).
    Same,
    Added,
    Removed,
    /// «⋯»: unchanged lines that are not shown.
    Gap,
}

pub struct DiffLine {
    pub kind: DiffKind,
    pub text: String,
}

/// The changes of one field of the project.
pub struct FieldDiff {
    pub label: &'static str,
    pub lines: Vec<DiffLine>,
}

pub struct ProjectSuggestionRow {
    pub id: i32,
    pub author: String,
    pub author_login: Option<String>,
    pub when: String,
    pub project_title: String,
    pub project_slug: String,
    /// The project was edited after the suggestion was written.
    pub outdated: bool,
    pub diffs: Vec<FieldDiff>,
    /// The reason why "approve" is not possible, if it is not.
    pub approve_block: Option<&'static str>,
    /// The project text of the suggestion (the reviewer may change it).
    pub body: String,
}

pub fn review_project_suggestions(rows: &[ProjectSuggestionRow], error: Option<&str>) -> Html {
    layout(
        "پیشنهادهای ویرایش پروژه",
        true,
        html! {
            h1 { "پیشنهادهای ویرایش پروژه" }

            p class="meta" {
                "خط سبز (+) چیزی است که اضافه می‌شود و خط قرمز (−) چیزی که برداشته می‌شود. "
                "با «تأیید» همین تغییرها روی پروژه اعمال می‌شود و نویسنده و بازبین ثبت می‌شوند. "
                "برای «رد»، نوشتن دلیل لازم است."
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

                        article class="suggestion-card status-pending" {
                            div class="suggestion-head" {
                                span {
                                    "پروژه: "
                                    a href=(format!("/projects/{}", row.project_slug)) {
                                        (row.project_title)
                                    }
                                    " — از "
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

                            @if row.outdated {
                                div class="alert warning" {
                                    "این پروژه بعد از ارسال این پیشنهاد ویرایش شده است. "
                                    "تفاوت‌های زیر نسبت به متن «فعلی» پروژه است؛ "
                                    "تأیید، ویرایش‌های بعدی را رونویسی می‌کند."
                                }
                            }

                            @if row.diffs.is_empty() {
                                p class="meta" { "تفاوتی با متن فعلی پروژه ندارد." }
                            }

                            @for field in &row.diffs {
                                p class="panel-title" { (field.label) }
                                div class="diff" dir="auto" {
                                    @for line in &field.lines {
                                        @match line.kind {
                                            DiffKind::Added => {
                                                div class="diff-line diff-added" { "+ " (line.text) }
                                            }
                                            DiffKind::Removed => {
                                                div class="diff-line diff-removed" { "− " (line.text) }
                                            }
                                            DiffKind::Same => {
                                                div class="diff-line" { "  " (line.text) }
                                            }
                                            DiffKind::Gap => {
                                                div class="diff-line diff-gap" { "⋯ " (line.text) }
                                            }
                                        }
                                    }
                                }
                            }

                            form method="post" class="review-form" {
                                input type="hidden" name="id" value=(row.id);

                                @if can_approve {
                                    details class="edit-before" {
                                        summary { "ویرایش متن پروژه قبل از تایید (اختیاری)" }
                                        p class="review-hint" {
                                            "فقط متن اصلی پروژه را می‌توانید اینجا اصلاح کنید. "
                                            "اگر عوض کنید، نسخه‌ی شما منتشر می‌شود، نویسنده همچنان "
                                            "مشارکت‌کننده می‌ماند و شما به عنوان ویراستار ثبت می‌شوید. "
                                            "برای عنوان، خلاصه و بقیه، پیشنهاد را رد کنید یا بعد از "
                                            "تأیید مستقیم ویرایش کنید."
                                        }
                                        textarea class="edit-box"
                                                 name="body"
                                                 rows="16"
                                                 dir="auto"
                                                 spellcheck="false" { (row.body) }
                                    }
                                }

                                label for=(format!("note-{}", row.id)) {
                                    "یادداشت بازبین (برای رد کردن الزامی است)"
                                }
                                textarea id=(format!("note-{}", row.id))
                                         name="note"
                                         rows="2"
                                         dir="rtl"
                                         lang="fa" {}

                                @if row.outdated && can_approve {
                                    label class="check" {
                                        input type="checkbox" name="force" value="1" required;
                                        " می‌دانم پروژه تغییر کرده؛ جایگزین شود"
                                    }
                                }

                                @if let Some(reason) = row.approve_block {
                                    p class="meta" { (reason) }
                                }

                                div class="review-actions" {
                                    @if can_approve {
                                        button type="submit"
                                               formaction="/admin/project-suggestions/approve"
                                               class="btn-approve" {
                                            "✓ تأیید و اعمال"
                                        }
                                    }
                                    // `formnovalidate`: the tick above is needed only for "approve".
                                    button type="submit"
                                           formaction="/admin/project-suggestions/reject"
                                           formnovalidate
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

use maud::{Html, html};

use crate::views::layout::layout;

pub struct UserRow {
    pub id: i32,
    pub email: Option<String>,
    pub github_login: Option<String>,
    pub role: String,
    pub created_at: String,
    pub is_self: bool,
}

/// One line of the audit log, ready to show.
pub struct AuditRow {
    pub when: String,
    pub who: String,
    pub action: String,
    pub detail: String,
}

fn role_label(role: &str) -> &'static str {
    match role {
        "owner" => "مالک",
        "admin" => "مدیر",
        "blocked" => "مسدود",
        _ => "مشارکت‌کننده",
    }
}

fn action_label(action: &str) -> &str {
    match action {
        "user.role_changed" => "تغییر نقش",
        "user.deleted" => "حذف کاربر",
        "suggestion.approved" => "تأیید پیشنهاد ترجمه",
        "suggestion.rejected" => "رد پیشنهاد ترجمه",
        "project_suggestion.approved" => "تأیید پیشنهاد پروژه",
        "project_suggestion.rejected" => "رد پیشنهاد پروژه",
        other => other,
    }
}

pub fn users(rows: &[UserRow], audit: &[AuditRow], error: Option<&str>) -> Html {
    layout(
        "مدیریت کاربران",
        true,
        html! {
            h1 { "مدیریت کاربران" }

            p class="meta" {
                "کاربران جدید خودشان با حساب GitHub وارد می‌شوند و با نقش «مشارکت‌کننده» ساخته می‌شوند. "
                "کاربر مسدودشده هیچ دسترسی‌ای ندارد و فقط پیام مسدود بودن را می‌بیند."
            }

            @if let Some(err) = error {
                div class="alert error" { (err) }
            }

            div class="table-wrap" {
                table class="admin-table" {
                    thead {
                        tr {
                            th { "کاربر" }
                            th { "نقش" }
                            th { "تاریخ ساخت" }
                            th { "عملیات" }
                        }
                    }
                    tbody {
                        @for row in rows {
                            tr {
                                td {
                                    @if let Some(login) = &row.github_login {
                                        a href=(format!("https://github.com/{login}")) rel="noopener noreferrer" {
                                            bdi dir="ltr" { "@" (login) }
                                        }
                                    } @else {
                                        bdi dir="ltr" { (row.email.as_deref().unwrap_or("—")) }
                                    }
                                }
                                td { (role_label(&row.role)) }
                                td { bdi dir="ltr" { (row.created_at) } }
                                td {
                                    @if row.is_self {
                                        span class="meta" { "(شما)" }
                                    } @else if row.role == "owner" {
                                        span class="meta" { "—" }
                                    } @else {
                                        div class="row-actions" {
                                            form method="post"
                                                 action="/admin/users/role"
                                                 class="role-form"
                                                 data-confirm="نقش این کاربر عوض شود؟" {
                                                input type="hidden" name="id" value=(row.id);
                                                select name="role" aria-label="نقش" {
                                                    option value="contributor" selected[row.role == "contributor"] { "مشارکت‌کننده" }
                                                    option value="admin" selected[row.role == "admin"] { "مدیر" }
                                                    option value="blocked" selected[row.role == "blocked"] { "مسدود" }
                                                }
                                                button type="submit" { "ثبت" }
                                            }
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
            }

            h2 { "آخرین رویدادها" }

            @if audit.is_empty() {
                p class="meta" { "هنوز رویدادی ثبت نشده است." }
            } @else {
                div class="table-wrap" {
                    table class="admin-table" {
                        thead {
                            tr {
                                th { "زمان" }
                                th { "انجام‌دهنده" }
                                th { "رویداد" }
                                th { "جزئیات" }
                            }
                        }
                        tbody {
                            @for line in audit {
                                tr {
                                    td { bdi dir="ltr" { (line.when) } }
                                    td { bdi dir="ltr" { (line.who) } }
                                    td { (action_label(&line.action)) }
                                    td { bdi dir="ltr" { (line.detail) } }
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

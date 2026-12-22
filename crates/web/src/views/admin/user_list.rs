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

fn role_label(role: &str) -> &'static str {
    match role {
        "owner" => "مالک",
        "admin" => "مدیر",
        "blocked" => "مسدود",
        _ => "مشارکت‌کننده",
    }
}

pub fn users(rows: &[UserRow], error: Option<&str>) -> Html {
    layout(
        "مدیریت کاربران",
        true,
        html! {
            h1 { "مدیریت کاربران" }

            p class="meta" {
                "کاربران جدید خودشان با حساب GitHub وارد می‌شوند و با نقش «مشارکت‌کننده» ساخته می‌شوند."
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

            p { a href="/admin" { "→ بازگشت به پنل" } }
        },
    )
}

use maud::{Html, html};

use crate::views::layout::layout;

pub struct UserRow {
    pub id: i32,
    pub email: String,
    pub role: String,
    pub created_at: String,
    pub is_self: bool,
}

fn role_label(role: &str) -> &'static str {
    match role {
        "owner" => "مالک",
        "admin" => "مدیر",
        _ => "مشارکت‌کننده",
    }
}

pub fn users(rows: &[UserRow], error: Option<&str>) -> Html {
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

            h2 { "افزودن کاربر" }
            form method="post" action="/admin/users/new" class="admin-form" {
                label {
                    "ایمیل"
                    input type="email" name="email" required autocomplete="off" dir="ltr";
                }
                label {
                    "رمز عبور (حداقل ۱۲ کاراکتر)"
                    input type="password" name="password" required minlength="12" maxlength="1024" autocomplete="new-password" dir="ltr";
                }
                label class="check" {
                    input type="checkbox" name="is_admin";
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

use maud::{Html, html};

use crate::views::layout::layout;

pub fn admin_dashboard(email: &str, draft_count: usize) -> Html {
    layout(
        "پنل مدیریت",
        true,
        html! {
            h1 { "پنل مدیریت" }
            p class="meta" { "وارد شده با: " bdi dir="ltr" { (email) } }

            div class="admin-cards" {
                a href="/admin/drafts" { "ترجمه‌های پیش‌نویس (" (draft_count) ")" }
                a href="/admin/projects" { "مدیریت پروژه‌ها" }
                a href="/admin/users" { "مدیریت کاربران" }
                a href="/admin/orphans" { "ترجمه‌های یتیم" }
                a href="/" { "مشاهده‌ی کتاب" }
            }
        },
    )
}

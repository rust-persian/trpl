use maud::{Html, html};

use crate::views::layout::layout;

pub fn admin_dashboard(name: &str, draft_count: usize, pending_count: u64, is_owner: bool) -> Html {
    layout(
        "پنل مدیریت",
        true,
        html! {
            h1 { "پنل مدیریت" }
            p class="meta" { "وارد شده با: " bdi dir="ltr" { (name) } }

            div class="admin-cards" {
                a href="/admin/suggestions" { "پیشنهادهای در انتظار (" (pending_count) ")" }
                a href="/admin/drafts" { "ترجمه‌های پیش‌نویس (" (draft_count) ")" }
                a href="/admin/projects" { "مدیریت پروژه‌ها" }
                @if is_owner {
                    a href="/admin/users" { "مدیریت کاربران" }
                }
                a href="/admin/orphans" { "ترجمه‌های یتیم" }
                a href="/" { "مشاهده‌ی کتاب" }
            }
        },
    )
}

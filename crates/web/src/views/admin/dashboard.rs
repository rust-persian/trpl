use maud::{Html, html};

use crate::views::{icons, layout::layout};

/// A card for a queue: the number of waiting items is the main thing.
/// `tone` picks the colour (see `.tone-*` in `admin.css`).
fn queue_card(
    href: &str,
    tone: &str,
    icon: &'static str,
    count: u64,
    title: &str,
    text: &str,
) -> Html {
    html! {
        a class={ "dash-card dash-queue tone-" (tone) @if count > 0 { " is-waiting" } } href=(href) {
            span class="dash-top" {
                span class="dash-icon" { (Html::from_already_escaped(icon.to_string())) }
                span class="dash-count" { (count) }
            }
            span class="dash-title" { (title) }
            span class="dash-text" { (text) }
        }
    }
}

/// A card for a tool page: an icon next to a title and a short explanation.
fn tool_card(href: &str, tone: &str, icon: &'static str, title: &str, text: &str) -> Html {
    html! {
        a class={ "dash-card dash-tool tone-" (tone) } href=(href) {
            span class="dash-icon" { (Html::from_already_escaped(icon.to_string())) }
            span class="dash-body" {
                span class="dash-title" { (title) }
                span class="dash-text" { (text) }
            }
        }
    }
}

pub fn admin_dashboard(
    name: &str,
    draft_count: usize,
    pending_count: u64,
    pending_projects: u64,
    is_owner: bool,
) -> Html {
    layout(
        "پنل مدیریت",
        true,
        html! {
            h1 { "پنل مدیریت" }
            p class="meta" { "وارد شده با: " bdi dir="ltr" { (name) } }

            h2 class="dash-heading" { "در انتظار رسیدگی" }
            div class="dash-grid dash-grid-queues" {
                (queue_card(
                    "/admin/suggestions", "blue", icons::SUGGESTIONS, pending_count,
                    "پیشنهادهای ترجمه", "ترجمه‌هایی که مشارکت‌کنندگان فرستاده‌اند",
                ))
                (queue_card(
                    "/admin/project-suggestions", "violet", icons::PROJECTS, pending_projects,
                    "پیشنهادهای پروژه", "ویرایش‌های پیشنهادی برای پروژه‌ها",
                ))
                (queue_card(
                    "/admin/drafts", "amber", icons::EDIT,
                    u64::try_from(draft_count).unwrap_or(u64::MAX),
                    "ترجمه‌های پیش‌نویس", "ترجمه‌هایی که هنوز بازبینی نشده‌اند",
                ))
            }

            h2 class="dash-heading" { "مدیریت" }
            div class="dash-grid dash-grid-tools" {
                (tool_card(
                    "/admin/projects", "violet", icons::PROJECTS,
                    "مدیریت پروژه‌ها", "افزودن، ویرایش و حذف پروژه‌های تمرینی",
                ))
                @if is_owner {
                    (tool_card(
                        "/admin/users", "green", icons::USERS,
                        "مدیریت کاربران", "نقش‌ها و دسترسی‌ها، و گزارش تغییرات",
                    ))
                }
                (tool_card(
                    "/admin/orphans", "red", icons::ARCHIVE,
                    "ترجمه‌های یتیم", "ترجمه‌هایی که متن انگلیسی‌شان تغییر کرده",
                ))
                (tool_card(
                    "/", "blue", icons::BOOK,
                    "مشاهده‌ی کتاب", "رفتن به فهرست فصل‌ها",
                ))
            }
        },
    )
}

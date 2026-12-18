use maud::{Markup, html};

use crate::{queries::Orphan, views::layout::layout};

pub fn orphans(items: &[Orphan]) -> Markup {
    layout(
        "ترجمه‌های یتیم",
        true,
        html! {
            h1 { "ترجمه‌های یتیم" }
            p class="meta" {
                "ترجمه‌هایی که بلوک اصلی‌شان در آخرین نسخه نیست "
                "(متن اصلی تغییر کرده یا حذف شده)."
            }

            @if items.is_empty() {
                p { "ترجمه‌ی یتیمی وجود ندارد." }
            } @else {
                div class="admin-actions" {
                    form method="post"
                         action="/admin/orphans/delete-all"
                         class="inline-form"
                         data-confirm="همه‌ی ترجمه‌های یتیم حذف می‌شوند. مطمئن هستید؟" {
                        button type="submit" class="btn-danger" {
                            "حذف همه (" (items.len()) ")"
                        }
                    }
                }
            }

            @for item in items {
                div class="orphan" {
                    @if let Some(source) = &item.old_source {
                        pre class="source" dir="ltr" lang="en" { (source) }
                    } @else {
                        p class="meta" { "متن اصلی این ترجمه در دیتابیس پیدا نشد." }
                    }

                    div class="orphan-body" dir="rtl" lang="fa" { (item.body) }

                    form method="post"
                         action="/admin/orphans/delete"
                         data-confirm="آیا از حذف این ترجمه مطمئن هستید؟" {
                        input type="hidden" name="hash" value=(item.hash);
                        button type="submit" { "حذف" }
                    }
                }
            }

            p { a href="/admin" { "→ بازگشت به پنل" } }
        },
    )
}

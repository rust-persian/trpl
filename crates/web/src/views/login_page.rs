use maud::{Markup, html};

use super::layout::layout;

pub fn login(error: Option<&str>) -> Markup {
    layout(
        "ورود مدیر",
        false,
        html! {
            h1 { "ورود مدیر" }

            @if let Some(err) = error {
                div class="alert error" { (err) }
            }

            form method="post" action="/admin/login" class="admin-form" {
                label {
                    "ایمیل"
                    input type="email" name="email" required autocomplete="username" dir="ltr";
                }
                label {
                    "رمز عبور"
                    input type="password" name="password" required autocomplete="current-password" dir="ltr";
                }
                div {
                    button type="submit" { "ورود" }
                }
            }

            p { a href="/" { "→ بازگشت به کتاب" } }
        },
    )
}

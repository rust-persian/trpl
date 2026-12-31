use maud::{Html, html};

use super::{icons, layout::layout};
use crate::auth::LOGIN_PATH;

/// The normal login page: one big "Continue with GitHub" button.
pub fn login(error: Option<&str>) -> Html {
    layout(
        "ورود",
        false,
        html! {
            div class="login-card" {
                h1 { "ورود به پنل" }
                p class="login-lead" {
                    "برای مشارکت در ترجمه ها یا پروژه های Rust، لطفا با حساب GitHub خود وارد شوید."
                }

                @if let Some(err) = error {
                    div class="alert error" { (err) }
                }

                a href="/auth/github" class="github-button" {
                    (Html::from_already_escaped(icons::GITHUB.to_string()))
                    span { "ادامه با GitHub" }
                }

                ul class="login-notes" {
                    li { "توجه: فقط نام کاربری گیت هاب شما استفاده می‌شود و ایمیل توسط برنامه قابل مشاهده نیست." }
                    li { "بعد از ورود ، می‌توانید در ترجمه کتاب TRPL به ما کمک کنید یا پروژه های آموزشی مفید با قدرت Rust اضافه کنید." }
                }

                p class="login-back" { a href="/" { "→ بازگشت به کتاب" } }
            }
        },
    )
}

/// The emergency page of the owner (email + password).
/// It is reachable only when `ALLOW_PASSWORD_LOGIN=true`; nothing links to it.
pub fn emergency_login(error: Option<&str>) -> Html {
    layout(
        "ورود اضطراری",
        false,
        html! {
            div class="login-card" {
                h1 { "ورود اضطراری مالک" }
                p class="login-lead" {
                    "این صفحه فقط برای وقتی است که ورود با GitHub ممکن نیست."
                }

                @if let Some(err) = error {
                    div class="alert error" { (err) }
                }

                form method="post" action="/admin/emergency" class="admin-form" {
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

                p class="login-back" { a href=(LOGIN_PATH) { "→ ورود با GitHub" } }
            }
        },
    )
}

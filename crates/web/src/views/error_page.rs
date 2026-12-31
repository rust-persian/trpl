//! The page a visitor sees when something goes wrong: a big icon, the error
//! number, a short explanation and buttons that lead somewhere useful.

use axum::http::StatusCode;
use maud::{Html, html};

use super::layout::{Viewer, layout_error};
use crate::auth::LOGOUT_PATH;

/// Why a logged-in user got 403. It only changes the text of the page.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Denial {
    /// The page is for the owner and the admins.
    StaffOnly,
    /// The page is for the owner.
    OwnerOnly,
    /// The account was blocked by the owner.
    Blocked,
}

impl Denial {
    fn title(self) -> &'static str {
        match self {
            Self::StaffOnly | Self::OwnerOnly => "اجازه‌ی دسترسی ندارید",
            Self::Blocked => "حساب شما مسدود شده است",
        }
    }

    fn message(self) -> &'static str {
        match self {
            Self::StaffOnly => {
                "این صفحه فقط برای مدیران سایت است. شما وارد حساب خود شده‌اید ، اما این حساب دسترسی مدیریت ندارد."
            }
            Self::OwnerOnly => "این صفحه فقط برای مالک سایت است.",
            Self::Blocked => {
                "با این حساب نمی‌توانید وارد بخش مشارکت شوید. برای ادامه ، خارج شوید و با حساب GitHub دیگری وارد شوید. خواندن کتاب و پروژه‌ها همچنان آزاد است."
            }
        }
    }
}

/// Everything that differs from one error page to another.
struct ErrorInfo {
    /// The error number in Persian digits.
    code: &'static str,
    title: &'static str,
    message: &'static str,
    /// The shapes inside the `<svg>` of the icon.
    icon: &'static str,
    /// The CSS class that picks the color of the page.
    tone: &'static str,
    /// Can loading the same address again help?
    retry: bool,
}

// The icons: line drawings on a 24x24 grid.

/// A magnifier with an X: searched, found nothing.
const SEARCH_X: &str = r#"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/><path d="m8.5 8.5 5 5"/><path d="m13.5 8.5-5 5"/>"#;
/// An hourglass: wait a moment.
const HOURGLASS: &str = r#"<path d="M5 22h14"/><path d="M5 2h14"/><path d="M17 22v-4.2a2 2 0 0 0-.6-1.4L12 12l-4.4 4.4a2 2 0 0 0-.6 1.4V22"/><path d="M7 2v4.2a2 2 0 0 0 .6 1.4L12 12l4.4-4.4a2 2 0 0 0 .6-1.4V2"/>"#;
/// A shield with an X: not allowed.
const SHIELD_X: &str = r#"<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10Z"/><path d="m9.5 9.5 5 5"/><path d="m14.5 9.5-5 5"/>"#;
/// A lock: log in first.
const LOCK: &str =
    r#"<rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>"#;
/// A circle with a line: this action does not work here.
const BAN: &str = r#"<circle cx="12" cy="12" r="10"/><path d="m4.9 4.9 14.2 14.2"/>"#;
/// A box: what was sent is too big.
const PACKAGE: &str = r#"<path d="M21 8a2 2 0 0 0-1-1.7l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.7l7 4a2 2 0 0 0 2 0l7-4a2 2 0 0 0 1-1.7Z"/><path d="m3.3 7 8.7 5 8.7-5"/><path d="M12 22V12"/>"#;
/// A warning triangle: the request is not understandable.
const TRIANGLE: &str = r#"<path d="m21.7 18-8-14a2 2 0 0 0-3.4 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.7-3Z"/><path d="M12 9v4"/><path d="M12 17h.01"/>"#;
/// A broken server: our own mistake.
const SERVER_CRASH: &str = r#"<path d="M6 10H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-2"/><path d="M6 14H4a2 2 0 0 0-2 2v4a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-4a2 2 0 0 0-2-2h-2"/><path d="M6 6h.01"/><path d="M6 18h.01"/><path d="m13 6-4 6h6l-4 6"/>"#;
/// A clock: busy or too slow.
const CLOCK: &str = r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/>"#;

fn info(status: StatusCode) -> ErrorInfo {
    let (code, title, message, icon, tone, retry) = match status.as_u16() {
        401 => (
            "۴۰۱",
            "ابتدا وارد شوید",
            "برای مشاهده این صفحه ، باید وارد حساب خود شوید.",
            LOCK,
            "warning",
            false,
        ),
        403 => (
            "۴۰۳",
            "اجازه‌ی دسترسی ندارید",
            "این درخواست پذیرفته نشد ؛ صفحه را دوباره باز کنید و از اول تلاش کنید.",
            SHIELD_X,
            "danger",
            false,
        ),
        404 => (
            "۴۰۴",
            "صفحه پیدا نشد",
            "سه احتمال وجود دارد: 1. آدرس را اشتباه وارد کرده‌اید 2. آدرس موردنظر با آدرس دیگری جابجا شده است 3. آدرس از سایت حذف شده است",
            SEARCH_X,
            "accent",
            false,
        ),
        405 => (
            "۴۰۵",
            "این کار اینجا ممکن نیست",
            "این نشانی چنین درخواستی را نمی‌پذیرد. از صفحه‌ی اصلی دوباره شروع کنید.",
            BAN,
            "warning",
            false,
        ),
        413 => (
            "۴۱۳",
            "متن ارسالی خیلی بزرگ است",
            "به صفحه‌ی قبل برگردید، متن را کوتاه‌تر کنید و دوباره بفرستید.",
            PACKAGE,
            "warning",
            false,
        ),
        429 => (
            "۴۲۹",
            "درخواست‌ها بیش از حد است",
            "به کجا چنین شتابان! چند دقیقه بعد دوباره تلاش کنید.",
            HOURGLASS,
            "warning",
            true,
        ),
        408 | 502..=504 => (
            "۵۰۳",
            "سرور الان پاسخ نمی‌دهد",
            "سرور شلوغ است یا پاسخ خیلی طول کشید. کمی بعد دوباره تلاش کنید.",
            CLOCK,
            "warning",
            true,
        ),
        // Every other 4xx: something in the request is wrong.
        400..=499 => (
            "۴۰۰",
            "درخواست نادرست است",
            "اطلاعات ارسالی کامل یا درست نبود. به صفحه‌ی قبل برگردید و دوباره تلاش کنید.",
            TRIANGLE,
            "warning",
            false,
        ),
        _ => (
            "۵۰۰",
            "خطایی از طرف ما رخ داد",
            "مشکل از سرور است ، نه از شما. کمی بعد دوباره تلاش کنید.",
            SERVER_CRASH,
            "danger",
            true,
        ),
    };

    ErrorInfo {
        code,
        title,
        message,
        icon,
        tone,
        retry,
    }
}

fn icon(shapes: &'static str) -> Html {
    html! {
        svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="64" height="64"
            fill="none" stroke="currentColor" stroke-width="1.5"
            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
            // Our own constants, never text from a visitor.
            (Html::from_already_escaped(shapes.to_string()))
        }
    }
}

/// `can_retry` is true only for a GET request: reloading after a failed form
/// would not send the form again. `account` decides what the top bar shows.
/// `denial` is set when a guard of the routes refused a logged-in user.
pub fn error_page(
    status: StatusCode,
    can_retry: bool,
    account: Option<Viewer>,
    denial: Option<Denial>,
) -> Html {
    let info = info(status);
    let title = denial.map_or(info.title, Denial::title);
    let message = denial.map_or(info.message, Denial::message);

    layout_error(
        title,
        account,
        html! {
            section class={ "error-page " (info.tone) } {
                div class="error-icon" { (icon(info.icon)) }
                @if status == StatusCode::NOT_FOUND {
                    p class="error-motto" { "گشتم ، نبود ؛ نگرد ، نیست!" }
                }
                p class="error-code" { (info.code) }
                h1 { (title) }
                p class="error-message" { (message) }
                div class="error-actions" {
                    @if denial == Some(Denial::Blocked) {
                        // Logout changes data, so it is a form (POST), not a link.
                        form method="post" action=(LOGOUT_PATH) {
                            button type="submit" class="error-button primary" {
                                "خروج و ورود با حساب دیگر"
                            }
                        }
                        a class="error-button" href="/" { "فهرست کتاب" }
                    } @else if info.retry && can_retry {
                        // An empty address means "this same page".
                        a class="error-button primary" href="" { "تلاش دوباره" }
                        a class="error-button" href="/" { "فهرست کتاب" }
                    } @else {
                        a class="error-button primary" href="/" { "فهرست کتاب" }
                        a class="error-button" href="/projects" { "پروژه‌ها" }
                    }
                }
            }
        },
    )
}

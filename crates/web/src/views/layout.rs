use book_core::{LICENSE_APACHE_URL, LICENSE_MIT_URL, UPSTREAM_REPO};
use maud::{DOCTYPE, Html, html};

use super::icons;

/// The frame of every page: head, header, footer and floating buttons.
///
/// `admin` is true only for a logged-in admin (and for the admin pages).
/// Everything that is for admins is wrapped in `@if admin`, so for visitors
/// it is not in the HTML at all.
pub fn layout(title: &str, admin: bool, content: Html) -> Html {
    page(
        title,
        admin,
        html! {
            main class="container" { (content) }
        },
    )
}

/// Like `layout`, but with a side menu next to the content.
/// The sidebar comes first in the HTML, so in a right-to-left page
/// it is shown on the right.
pub fn layout_with_sidebar(title: &str, admin: bool, sidebar: Html, content: Html) -> Html {
    page(
        title,
        admin,
        html! {
            div class="with-sidebar" {
                (sidebar)
                main class="container" { (content) }
            }
        },
    )
}

fn page(title: &str, admin: bool, body: Html) -> Html {
    html! {
        (DOCTYPE)
        html lang="fa" dir="rtl" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                link rel="stylesheet" href="/static/css/app.css";
                link rel="stylesheet" href="/static/css/prose.css";
                link rel="stylesheet" href="/static/css/highlight.css";
                link rel="stylesheet" href="/static/css/admin.css";
                link rel="stylesheet" href="/static/css/extras.css";
                link rel="stylesheet" href="/static/css/translate.css";
                link rel="stylesheet" href="/static/css/projects.css";
                link rel="stylesheet" href="/static/css/editor.css";
                link
                    rel="preload"
                    href="/static/fonts/IRANSansX-Regular.woff2"
                    as="font"
                    type="font/woff2"
                    crossorigin="anonymous";
                link
                    rel="preload"
                    href="/static/fonts/IRANSansX-Bold.woff2"
                    as="font"
                    type="font/woff2"
                    crossorigin="anonymous";
                script src="/static/js/code-copy.js" defer {}
                script src="/static/js/callouts.js" defer {}
                script src="/static/js/confirm.js" defer {}
                script src="/static/js/scroll-fab.js" defer {}
                script src="/static/js/links.js" defer {}
                script src="/static/js/toc.js" defer {}
                script src="/static/js/project-more.js" defer {}
                @if admin {
                    script src="/static/js/edit-mode.js" defer {}
                    script src="/static/js/copy-source.js" defer {}
                    script src="/static/js/translate-form.js" defer {}
                    script src="/static/js/project-form.js" defer {}
                }
            }
            body {
                (header(admin))
                (body)
                (footer())
                (scroll_buttons())
            }
        }
    }
}

/// The top bar. Every label that is long has a short twin
/// (`*-full` and `*-short`); `extras.css` shows the short one on narrow
/// screens, so the bar stays on one line even for an admin.
/// A visitor who is not logged in sees a "login" link instead of the admin menu.
fn header(admin: bool) -> Html {
    html! {
        header class="site-header" {
            div class="container" {
                a href="/" class="site-brand" {
                    span class="brand-full" { "کتاب Rust به فارسی" }
                    span class="brand-short" { "Rust فارسی" }
                }
                a href="/projects" class="projects-link" { "پروژه‌ها" }
                @if admin {
                    nav class="admin-nav" {
                        a href="/admin" {
                            span class="nav-full" { "پنل مدیریت" }
                            span class="nav-short" { "پنل" }
                        }
                        form method="post" action="/admin/logout" class="inline-form" {
                            button type="submit" class="link-button" { "خروج" }
                        }
                    }
                } @else {
                    a href="/admin/login" class="login-link" { "ورود" }
                }
            }
        }
    }
}

/// Credit and license of the original book (MIT or Apache-2.0).
fn footer() -> Html {
    html! {
        footer class="site-footer container" {
            p {
                "متن اصلی کتاب © "
                a href=(UPSTREAM_REPO) target="_blank" rel="noopener noreferrer" {
                    bdi dir="ltr" { "The Rust Project Developers" }
                }
                "، تحت مجوز "
                a href=(LICENSE_MIT_URL) target="_blank" rel="noopener noreferrer" {
                    bdi dir="ltr" { "MIT" }
                }
                " یا "
                a href=(LICENSE_APACHE_URL) target="_blank" rel="noopener noreferrer" {
                    bdi dir="ltr" { "Apache-2.0" }
                }
                ". این ترجمه غیررسمی است."
            }
        }
    }
}

/// Floating "go to top / bottom" buttons. `scroll-fab.js` shows
/// them only on long pages.
fn scroll_buttons() -> Html {
    html! {
        div class="fab-group" {
            button type="button" class="fab" id="fab-top" hidden
                   title="رفتن به بالای صفحه"
                   aria-label="رفتن به بالای صفحه" {
                (Html::from_already_escaped(icons::ARROW_UP.to_string()))
            }
            button type="button" class="fab" id="fab-bottom" hidden
                   title="رفتن به پایین صفحه"
                   aria-label="رفتن به پایین صفحه" {
                (Html::from_already_escaped(icons::ARROW_DOWN.to_string()))
            }
        }
    }
}

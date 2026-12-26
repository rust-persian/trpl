use book_core::{LICENSE_APACHE_URL, LICENSE_MIT_URL, UPSTREAM_REPO};
use maud::{DOCTYPE, Html, html};

use super::{assets::asset, icons, seo::Seo};

/// Who is looking at the page. It decides the top bar, the scripts and the
/// edit controls, and also which cached copy of a page is served.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Viewer {
    /// Not logged in.
    Guest,
    /// Logged in, but not staff: may suggest translations.
    Contributor,
    /// Owner or admin.
    Staff,
}

impl Viewer {
    pub fn from_admin(admin: bool) -> Self {
        if admin { Self::Staff } else { Self::Guest }
    }

    pub fn of_user(is_staff: bool) -> Self {
        if is_staff {
            Self::Staff
        } else {
            Self::Contributor
        }
    }

    pub fn is_staff(self) -> bool {
        self == Self::Staff
    }

    /// Logged in (contributor or staff).
    pub fn is_member(self) -> bool {
        self != Self::Guest
    }

    /// The first part of the key of a cached page.
    pub fn cache_key(self) -> &'static str {
        match self {
            Self::Guest => "public",
            Self::Contributor => "contributor",
            Self::Staff => "admin",
        }
    }
}

/// The frame of every page: head, header, footer and floating buttons.
///
/// `admin` is true only for a logged-in admin (and for the admin pages).
/// Everything that is for admins is wrapped in `@if admin`, so for visitors
/// it is not in the HTML at all.
pub fn layout(title: &str, admin: bool, content: Html) -> Html {
    layout_as(title, Viewer::from_admin(admin), content)
}

/// Like `layout`, for pages that also know the contributor.
/// These pages (forms, account, admin) are never listed by search engines.
pub fn layout_as(title: &str, viewer: Viewer, content: Html) -> Html {
    page(
        title,
        None,
        viewer,
        html! {
            main class="container" { (content) }
        },
    )
}

/// A public page: like `layout_as`, plus the tags for search engines.
pub fn layout_public(seo: &Seo, viewer: Viewer, content: Html) -> Html {
    page(
        &seo.full_title(),
        Some(seo),
        viewer,
        html! {
            main class="container" { (content) }
        },
    )
}

/// Like `layout_public`, but with a side menu next to the content.
/// The sidebar comes first in the HTML, so in a right-to-left page
/// it is shown on the right.
pub fn layout_with_sidebar(seo: &Seo, viewer: Viewer, sidebar: Html, content: Html) -> Html {
    page(
        &seo.full_title(),
        Some(seo),
        viewer,
        html! {
            div class="with-sidebar" {
                (sidebar)
                main class="container" { (content) }
            }
        },
    )
}

fn page(title: &str, seo: Option<&Seo>, viewer: Viewer, body: Html) -> Html {
    html! {
        (DOCTYPE)
        html lang="fa" dir="rtl" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                (icon_tags())
                @if let Some(seo) = seo {
                    (seo.head_tags())
                } @else {
                    meta name="robots" content="noindex";
                }
                link rel="stylesheet" href=(asset("/static/css/app.css"));
                link rel="stylesheet" href=(asset("/static/css/prose.css"));
                link rel="stylesheet" href=(asset("/static/css/highlight.css"));
                link rel="stylesheet" href=(asset("/static/css/admin.css"));
                link rel="stylesheet" href=(asset("/static/css/extras.css"));
                link rel="stylesheet" href=(asset("/static/css/translate.css"));
                link rel="stylesheet" href=(asset("/static/css/projects.css"));
                link rel="stylesheet" href=(asset("/static/css/editor.css"));
                link rel="stylesheet" href=(asset("/static/css/pager.css"));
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
                script src=(asset("/static/js/code-copy.js")) defer {}
                script src=(asset("/static/js/callouts.js")) defer {}
                script src=(asset("/static/js/confirm.js")) defer {}
                script src=(asset("/static/js/scroll-fab.js")) defer {}
                script src=(asset("/static/js/links.js")) defer {}
                script src=(asset("/static/js/toc.js")) defer {}
                script src=(asset("/static/js/project-more.js")) defer {}
                // The translation form and the edit toggle are for every
                // logged-in user (staff edit, contributors suggest).
                @if viewer.is_member() {
                    script src=(asset("/static/js/edit-mode.js")) defer {}
                    script src=(asset("/static/js/copy-source.js")) defer {}
                    script src=(asset("/static/js/translate-form.js")) defer {}
                }
                // The project form is used by staff (direct save) and by
                // contributors (suggestion).
                @if viewer.is_member() {
                    script src=(asset("/static/js/project-form.js")) defer {}
                }
            }
            body {
                (header(viewer))
                (body)
                (footer())
                (scroll_buttons())
            }
        }
    }
}

/// The icon of the site: the browser tab, bookmarks and the phone home screen.
/// The SVG is sharp at every size; the `.ico` is for browsers without SVG.
fn icon_tags() -> Html {
    html! {
        link rel="icon" href="/favicon.ico" sizes="32x32";
        link rel="icon" type="image/svg+xml" href=(asset("/static/icons/favicon.svg"));
        link rel="apple-touch-icon" href=(asset("/static/icons/apple-touch-icon.png"));
        link rel="manifest" href=(asset("/static/icons/site.webmanifest"));
        meta name="theme-color" media="(prefers-color-scheme: light)" content="#ffffff";
        meta name="theme-color" media="(prefers-color-scheme: dark)" content="#0d1117";
    }
}

/// The top bar. Every label that is long has a short twin
/// (`*-full` and `*-short`); `extras.css` shows the short one on narrow
/// screens, so the bar stays on one line even for an admin.
/// A visitor who is not logged in sees a "login" link instead of a menu.
fn header(viewer: Viewer) -> Html {
    html! {
        header class="site-header" {
            div class="container" {
                a href="/" class="site-brand" {
                    span class="brand-full" { "کتاب Rust به فارسی" }
                    span class="brand-short" { "Rust فارسی" }
                }
                a href="/projects" class="projects-link" { "پروژه‌ها" }
                @match viewer {
                    Viewer::Staff => {
                        nav class="admin-nav" {
                            a href="/admin" {
                                span class="nav-full" { "پنل مدیریت" }
                                span class="nav-short" { "پنل" }
                            }
                            form method="post" action="/admin/logout" class="inline-form" {
                                button type="submit" class="link-button" { "خروج" }
                            }
                        }
                    }
                    Viewer::Contributor => {
                        nav class="admin-nav" {
                            a href="/account/suggestions" {
                                span class="nav-full" { "پیشنهادهای من" }
                                span class="nav-short" { "پیشنهادها" }
                            }
                            form method="post" action="/admin/logout" class="inline-form" {
                                button type="submit" class="link-button" { "خروج" }
                            }
                        }
                    }
                    Viewer::Guest => {
                        a href="/admin/login" class="login-link" { "ورود" }
                    }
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

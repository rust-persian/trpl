use book_core::{LICENSE_APACHE_URL, LICENSE_MIT_URL, UPSTREAM_REPO};
use maud::{DOCTYPE, Html, html};

use super::{
    assets::{asset, stylesheet_url},
    icons,
    search::search_dialog,
    seo::Seo,
};
use crate::auth::{LOGIN_PATH, LOGOUT_PATH};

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
        Some(viewer),
        None,
        html! {
            main class="container" { (content) }
        },
    )
}

/// Like `layout_as`, with a class on `<body>` for pages that need their own
/// layout, such as the translation and project forms.
pub fn layout_form(title: &str, viewer: Viewer, body_class: &str, content: Html) -> Html {
    page(
        title,
        None,
        Some(viewer),
        Some(body_class),
        html! {
            main class="container" { (content) }
        },
    )
}

/// The frame of an error page. `account` is `None` when we do not know who is
/// looking; then the top bar shows neither "login" nor a member menu.
pub fn layout_error(title: &str, account: Option<Viewer>, content: Html) -> Html {
    page(
        title,
        None,
        account,
        None,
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
        Some(viewer),
        None,
        html! {
            main class="container" { (content) }
        },
    )
}

/// Like `layout_public`, but with side panels next to the content:
/// the chapter list (`chapters`) and the headings of the page (`outline`).
///
/// The order in the HTML matters: in a right-to-left page the first child of
/// the grid is on the right and the last one on the left.
pub fn layout_with_panels(
    seo: &Seo,
    viewer: Viewer,
    chapters: Option<Html>,
    outline: Option<Html>,
    content: Html,
) -> Html {
    // `with-sidebar` is the grid of the chapter pages (extras.css);
    // `with-outline` is for pages that only have headings (outline.css).
    let class = match (&chapters, &outline) {
        (Some(_), Some(_)) => Some("with-sidebar has-outline"),
        (Some(_), None) => Some("with-sidebar"),
        (None, Some(_)) => Some("with-outline"),
        (None, None) => None,
    };

    page(
        &seo.full_title(),
        Some(seo),
        Some(viewer),
        None,
        html! {
            div class=[class] {
                @if let Some(panel) = chapters {
                    (panel)
                }
                main class="container" { (content) }
                @if let Some(panel) = outline {
                    (panel)
                }
            }
        },
    )
}

fn page(
    title: &str,
    seo: Option<&Seo>,
    account: Option<Viewer>,
    body_class: Option<&str>,
    body: Html,
) -> Html {
    // Unknown visitors get the scripts of a guest.
    let viewer = account.unwrap_or(Viewer::Guest);

    html! {
        (DOCTYPE)
        html lang="fa" dir="rtl" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                (icon_tags())
                // No `defer`: the theme must be set before the first paint,
                // otherwise a dark page flashes white. It stays a file (not
                // inline) because the CSP does not allow inline scripts.
                script src=(asset("/static/js/theme.js")) {}
                @if let Some(seo) = seo {
                    (seo.head_tags())
                } @else {
                    meta name="robots" content="noindex";
                }
                link rel="stylesheet" href=(stylesheet_url());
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
                script src=(asset("/static/js/outline.js")) defer {}
                script src=(asset("/static/js/project-more.js")) defer {}
                // After code-copy.js: it may press the eye button of a code block.
                script src=(asset("/static/js/search.js")) defer {}
                // The translation form and the edit toggle are for every
                // logged-in user (staff edit, contributors suggest).
                @if viewer.is_member() {
                    script src=(asset("/static/js/edit-mode.js")) defer {}
                    script src=(asset("/static/js/copy-source.js")) defer {}
                    script src=(asset("/static/js/translate-form.js")) defer {}
                    // Saves, reviews and deletes without reloading the page.
                    // It must come after confirm.js.
                    script src=(asset("/static/js/block-actions.js")) defer {}
                }
                // The project form is used by staff (direct save) and by
                // contributors (suggestion).
                @if viewer.is_member() {
                    script src=(asset("/static/js/project-form.js")) defer {}
                    // Search and chips of the prerequisites, rows of the crates.
                    script src=(asset("/static/js/project-fields.js")) defer {}
                }
            }
            body class=[body_class] {
                (header(account))
                (body)
                (footer())
                (scroll_buttons())
                (search_dialog())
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
        meta name="theme-color" media="(prefers-color-scheme: light)" content="#faf8f4";
        meta name="theme-color" media="(prefers-color-scheme: dark)" content="#17191e";
    }
}

/// The top bar: the logo, the links with their icons and, for members, the
/// logout button. On narrow screens `header.css` hides the labels (screen
/// readers still hear them), so the bar stays on one line even for an admin.
/// `toc.js` and `edit-mode.js` add their buttons to `.container`.
fn header(account: Option<Viewer>) -> Html {
    html! {
        header class="site-header" {
            div class="container" {
                a href="/" class="site-brand" title="کتاب Rust به فارسی"
                  aria-label="کتاب Rust به فارسی، صفحه‌ی اصلی" {
                    img src=(asset("/static/icons/favicon.svg")) alt="" width="40" height="40";
                }
                a href="/projects" class="nav-item" title="پروژه‌ها" {
                    (icon(icons::PROJECTS))
                    span class="nav-label" { "پروژه‌ها" }
                }
                // Hidden until `search.js` can really open the window.
                button type="button" class="nav-item search-button" hidden
                       title="جستجو (/ یا Ctrl+K)" {
                    (icon(icons::SEARCH))
                    span class="nav-label" { "جستجو" }
                }
                (theme_button())
                @match account {
                    Some(Viewer::Staff) => {
                        nav class="admin-nav" {
                            a href="/admin" class="nav-item" title="پنل مدیریت" {
                                (icon(icons::DASHBOARD))
                                span class="nav-label" { "پنل مدیریت" }
                            }
                            (logout_button())
                        }
                    }
                    Some(Viewer::Contributor) => {
                        nav class="admin-nav" {
                            a href="/account/suggestions" class="nav-item" title="پیشنهادهای من" {
                                (icon(icons::SUGGESTIONS))
                                span class="nav-label" { "پیشنهادهای من" }
                            }
                            (logout_button())
                        }
                    }
                    Some(Viewer::Guest) => {
                        a href=(LOGIN_PATH) class="nav-item login-link" title="ورود" {
                            (icon(icons::LOG_IN))
                            span class="nav-label" { "ورود" }
                        }
                    }
                    None => {}
                }
            }
        }
    }
}

/// Switches between the light and the dark theme. `theme.js` handles the
/// click and writes the label; CSS shows the matching icon.
fn theme_button() -> Html {
    html! {
        button type="button" class="theme-toggle" title="تغییر تم روشن و تاریک"
               aria-label="تغییر تم روشن و تاریک" {
            (icon(icons::MOON))
            (icon(icons::SUN))
        }
    }
}

fn logout_button() -> Html {
    html! {
        form method="post" action=(LOGOUT_PATH) class="inline-form" {
            button type="submit" class="nav-item logout-button" title="خروج" {
                (icon(icons::LOG_OUT))
                span class="nav-label" { "خروج" }
            }
        }
    }
}

/// One of the constants of `icons`, written into the page as it is.
fn icon(svg: &'static str) -> Html {
    Html::from_already_escaped(svg.to_string())
}

/// The GitHub organization of this translation and its repository.
const ORG_URL: &str = "https://github.com/rust-persian";
const REPO_URL: &str = "https://github.com/rust-persian/trpl";

/// The notice that the font license (fontiran.com) asks to keep in the page.
const FONT_NOTICE: &str = "<!--
This font is considered a proprietary software. To gain information about the laws regarding the use of these fonts, please visit www.fontiran.com
--------------------------------------------------------------------------------------
This set of fonts are used in this project under the license: (6T9ZQ4)
--------------------------------------------------------------------------------------
-->";

/// About the site and the original book, the links to GitHub with the
/// licenses, and the badge of the font license.
fn footer() -> Html {
    html! {
        footer class="site-footer" {
            div class="footer-inner" {
                section class="footer-about" {
                    a href="/" class="footer-brand" {
                        img src=(asset("/static/icons/favicon.svg")) alt="" width="36" height="36";
                        span { "کتاب Rust به فارسی" }
                    }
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
                section class="footer-project" {
                    a href=(ORG_URL) class="footer-github" target="_blank" rel="noopener noreferrer" {
                        (icon(icons::GITHUB))
                        span { "سازمان ما در GitHub" }
                    }
                    p {
                        a href=(REPO_URL) target="_blank" rel="noopener noreferrer" { "کد منبع سایت" }
                        " با مجوز "
                        a href={ (REPO_URL) "/blob/main/LICENSE-MIT" } target="_blank" rel="noopener noreferrer" {
                            bdi dir="ltr" { "MIT" }
                        }
                        " یا "
                        a href={ (REPO_URL) "/blob/main/LICENSE-APACHE" } target="_blank" rel="noopener noreferrer" {
                            bdi dir="ltr" { "Apache-2.0" }
                        }
                    }
                }
                section class="footer-font" {
                    (Html::from_already_escaped(FONT_NOTICE.to_string()))
                    a href="https://fontiran.com/license/6T9ZQ4" target="_blank" rel="noopener noreferrer" {
                        // A local copy: the CSP does not allow images of other sites.
                        img src=(asset("/static/icons/fontiran-badge.png")) alt="مجوز فونت ایران‌سنس"
                            width="88" height="88" loading="lazy";
                        span { "این وب‌سایت به‌صورت قانونی از فونت ایران‌سنس استفاده می‌کند." }
                    }
                }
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

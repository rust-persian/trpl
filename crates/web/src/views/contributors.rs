//! The «مشارکت کنندگان» chips: the first three people, and «+N» for the rest.

use entity::users;
use maud::{Html, html};

use super::projects::{more_button, more_dialog};

/// At most this many people are shown directly.
const VISIBLE_PEOPLE: usize = 3;

pub struct Contributor {
    login: String,
    github_id: i64,
}

impl Contributor {
    /// `None` for a user without a GitHub account. The login goes into a
    /// link, so only letters, digits and `-` are accepted.
    pub fn from_user(user: &users::Model) -> Option<Self> {
        let login = user.github_login.as_deref()?;
        let github_id = user.github_id?;

        let is_safe = !login.is_empty()
            && login.len() <= 39
            && login.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');

        is_safe.then(|| Self {
            login: login.to_string(),
            github_id,
        })
    }
}

/// One chip: the photo and the name, linked to the GitHub profile.
fn contributor_chip(item: &Contributor) -> Html {
    // The id of an account never changes, even when the login does.
    let avatar = format!(
        "https://avatars.githubusercontent.com/u/{}?s=48&v=4",
        item.github_id,
    );

    html! {
        a class="prereq-chip contributor-chip"
          href=(format!("https://github.com/{}", item.login))
          target="_blank"
          rel="noopener noreferrer"
          dir="ltr" {
            // The name is right next to the photo, so `alt` stays empty.
            img class="contributor-avatar"
                src=(avatar)
                alt=""
                width="20"
                height="20"
                loading="lazy"
                decoding="async";
            span { (item.login) }
        }
    }
}

pub fn contributor_list(items: &[Contributor]) -> Html {
    let (shown, rest) = items.split_at(items.len().min(VISIBLE_PEOPLE));

    html! {
        div class="contributors" {
            @if items.is_empty() {
                span class="meta" { "هنوز مشارکتی ثبت نشده است" }
            } @else {
                ul class="prereq-list" {
                    @for item in shown {
                        li { (contributor_chip(item)) }
                    }
                    @if !rest.is_empty() {
                        li { (more_button(rest.len(), items.len())) }
                    }
                }
                @if !rest.is_empty() {
                    (more_dialog(
                        "همه‌ی مشارکت کنندگان",
                        html! {
                            ul class="more-list" {
                                @for item in items {
                                    li { (contributor_chip(item)) }
                                }
                            }
                        },
                    ))
                }
            }
        }
    }
}

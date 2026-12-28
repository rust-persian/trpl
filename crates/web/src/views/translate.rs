use maud::{Html, html};

use super::{
    icons,
    layout::{Viewer, layout_form},
};

pub struct DraftNote {
    pub old_source: String,
    pub percent_label: String,
}

#[derive(Clone, Copy)]
pub enum FormMode {
    New,
    Edit,
    /// A contributor proposes a text; it waits for a review.
    Suggest,
}

/// Adds the anchor of the block to the address we return to, so the browser
/// scrolls to that block: `#b-<hash>` in a chapter, `#d-<hash>` on the drafts page.
///
/// The hash must be hex. Anything else is ignored, so a strange value can
/// never end up inside a `Location` header.
pub fn back_with_anchor(back: &str, hash: &str) -> String {
    if hash.is_empty() || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return back.to_string();
    }

    let prefix = if back == "/admin/drafts" { "d" } else { "b" };

    format!("{back}#{prefix}-{hash}")
}

/// The translation page: the English source and the Persian text box sit
/// side by side, and the save bar sticks to the bottom of the screen, so the
/// user never has to scroll down just to save.
pub fn translate_form(
    mode: FormMode,
    source: &str,
    body: &str,
    hash: &str,
    back: &str,
    error: Option<&str>,
    draft: Option<DraftNote>,
) -> Html {
    let (page_title, action, button_label) = match mode {
        FormMode::New => ("ثبت ترجمه", "/book/translate/new", "ثبت"),
        FormMode::Edit => ("ویرایش ترجمه", "/book/translate/edit", "ذخیره تغییرات"),
        FormMode::Suggest => ("پیشنهاد ترجمه", "/suggest/translation", "ارسال پیشنهاد"),
    };

    let viewer = match mode {
        FormMode::Suggest => Viewer::Contributor,
        FormMode::New | FormMode::Edit => Viewer::Staff,
    };

    let back_link = back_with_anchor(back, hash);

    layout_form(
        page_title,
        viewer,
        "wide-page translate-page",
        html! {
            @if let Some(err) = error {
                div class="alert error" { (err) }
            }

            @if matches!(mode, FormMode::Suggest) {
                div class="alert" {
                    "پیشنهاد شما ابتدا توسط مدیران بازبینی می‌شود و تا آن زمان در کتاب نمایش داده نمی‌شود. "
                    "با ارسال آن، اجازه می‌دهید متن شما با مجوز پروژه منتشر شود "
                    "و نام کاربری GitHub شما به‌عنوان مترجم این بخش ثبت شود."
                }
            }

            @if let Some(note) = &draft {
                (draft_notice(note))
            }

            form method="post" action=(action) class="translate-form" {
                input type="hidden" name="hash" value=(hash);
                input type="hidden" name="back" value=(back);

                div class="translate-grid" {
                    // Right column (the start side of a right-to-left page): the source.
                    section class="translate-panel" {
                        div class="panel-head" {
                            p class="panel-title" { "متن اصلی" }
                            button type="button"
                                   class="copy-source"
                                   data-copy-target="source-text"
                                   title="کپی متن اصلی در کلیپ‌بورد"
                                   aria-label="کپی متن اصلی در کلیپ‌بورد" {
                                (Html::from_already_escaped(icons::COPY.to_string()))
                                span class="copy-label" { "کپی متن اصلی" }
                            }
                        }
                        pre class="source" id="source-text" dir="ltr" lang="en" { (source) }
                    }

                    // Left column: the translation.
                    section class="translate-panel" {
                        div class="panel-head" {
                            label class="panel-title" for="translate-box" { "ترجمه فارسی" }
                        }
                        textarea class="translate-box"
                                 id="translate-box"
                                 name="translate-box"
                                 dir="rtl"
                                 lang="fa"
                                 autocomplete="off"
                                 autofocus
                                 placeholder="ترجمه فارسی را اینجا بنویسید..." { (body) }
                    }
                }

                // Always visible at the bottom of the screen.
                div class="translate-bar" {
                    button type="submit" { (button_label) }

                    span class="translate-hint" {
                        kbd class="translate-kbd" { "Ctrl + Enter" }
                        " برای ذخیره"
                    }

                    a class="translate-back" href=(back_link) {
                        @if back == "/admin/drafts" {
                            "→ بازگشت به فهرست پیش‌نویس‌ها"
                        } @else {
                            "→ بازگشت به فصل"
                        }
                    }
                }
            }
        },
    )
}

/// The warning shown when the box is filled with a translation of an older version.
fn draft_notice(note: &DraftNote) -> Html {
    html! {
        div class="alert warning" {
            "متن اصلی این بخش نسبت به نسخه‌ی قبل تغییر کرده است. "
            "ترجمه‌ی نسخه‌ی قبلی (شباهت " (note.percent_label) "٪) "
            "به‌عنوان پیش‌نویس در کادر قرار گرفت؛ حتماً آن را بازبینی کنید."
        }
        details {
            summary { "نمایش متن انگلیسی قدیمی" }
            pre class="source" dir="ltr" lang="en" { (note.old_source) }
        }
    }
}

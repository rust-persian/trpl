use maud::{Html, html};

use super::{icons, layout::layout};

pub struct DraftNote {
    pub old_source: String,
    pub percent_label: String,
}

#[derive(Clone, Copy)]
pub enum FormMode {
    New,
    Edit,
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
    };

    let back_link = back_with_anchor(back, hash);

    layout(
        page_title,
        true,
        html! {
            @if let Some(err) = error {
                div class="alert error" { (err) }
            }

            @if let Some(note) = &draft {
                (draft_notice(note))
            }

            div class="source-head" {
                p class="source-label" { "متن اصلی:" }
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

            form method="post" action=(action) {
                input type="hidden" name="hash" value=(hash);
                input type="hidden" name="back" value=(back);

                textarea class="translate-box"
                         rows="30" cols="80"
                         autocomplete="off"
                         name="translate-box"
                         placeholder="ترجمه فارسی را اینجا بنویسید..." { (body) }

                div {
                    button type="submit" { (button_label) }
                }
            }

            p {
                a href=(back_link) {
                    @if back == "/admin/drafts" {
                        "→ بازگشت به فهرست پیش‌نویس‌ها"
                    } @else {
                        "→ بازگشت به فصل"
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

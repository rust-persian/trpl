//! The search window that opens on every page, and its list of results.

use book_core::search::{MAX_QUERY_CHARS, Piece};
use maud::{Html, html};

use crate::routes::text::persian_digits;

/// Where to search.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SearchScope {
    All,
    Book,
    Projects,
    Code,
}

impl SearchScope {
    const EVERY: [Self; 4] = [Self::All, Self::Book, Self::Projects, Self::Code];

    /// The value of `in=` in the address. Unknown values mean «everything».
    pub fn from_key(key: &str) -> Self {
        Self::EVERY
            .into_iter()
            .find(|scope| scope.key() == key)
            .unwrap_or(Self::All)
    }

    fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Book => "book",
            Self::Projects => "projects",
            Self::Code => "code",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::All => "همه",
            Self::Book => "کتاب",
            Self::Projects => "پروژه‌ها",
            Self::Code => "فقط کد",
        }
    }
}

/// One line of the result list.
pub struct SearchHit {
    pub place: String,
    pub path: String,
    pub anchor: String,
    /// Empty for the hidden code of a project.
    pub pieces: Vec<Piece>,
    pub is_code: bool,
    pub is_project: bool,
    /// Found in the English original of a translated block.
    pub in_original: bool,
}

const HINT: &str = "کلمه یا تکه‌ای از متن یا کدِ موردنظرتان را بنویسید (حداقل دو حرف). \
                    فارسی و انگلیسی ، هردو جستجو می‌شوند.";

/// What is under the form. `search.js` asks the server for only this part
/// (see `routes/search.rs`). `results`: the hits and the total number of
/// matches; `None` when the query is too short.
pub fn search_results(input: &str, results: Option<&(Vec<SearchHit>, usize)>) -> Html {
    match results {
        Some((hits, total)) => result_list(input, hits, *total),
        None => html! { p class="meta" { (HINT) } },
    }
}

/// The window that `search.js` opens over the current page. It is closed
/// (so invisible) until then.
pub(super) fn search_dialog() -> Html {
    html! {
        dialog id="search-dialog" class="search-dialog" aria-label="جستجو" {
            div class="search-dialog-head" {
                (search_form())
                button type="button" class="search-close" aria-label="بستن جستجو" { "Esc" }
            }
            div class="search-dialog-body" data-hint=(HINT) {
                p class="meta" { (HINT) }
            }
        }
    }
}

/// `search.js` reads the fields of this form; it is never sent by itself.
fn search_form() -> Html {
    html! {
        form role="search" {
            input class="search-input" type="search" name="q" dir="rtl" autofocus
                  autocomplete="off" maxlength=(MAX_QUERY_CHARS)
                  aria-label="عبارت جستجو"
                  placeholder="«مالکیت» ، «تغییرپذیری» و ...";
            fieldset class="search-scopes" {
                legend { "محدوده‌ی جستجو" }
                @for option in SearchScope::EVERY {
                    label {
                        input type="radio" name="in" value=(option.key())
                              checked[option == SearchScope::All];
                        span { (option.label()) }
                    }
                }
            }
        }
    }
}

fn result_list(input: &str, hits: &[SearchHit], total: usize) -> Html {
    if hits.is_empty() {
        return html! {
            p class="search-count" role="status" {
                "موردی پیدا نشد! عبارت جستجوشده را تغییر داده و دوباره امتحان کنید."
            }
        };
    }

    html! {
        p class="search-count" role="status" {
            (persian_digits(total as u64)) " نتیجه"
            @if total > hits.len() {
                " ؛ " (persian_digits(hits.len() as u64))
                " نتیجه‌ی اول نشان داده شده است. برای دقیق‌تر شدن جستجو ، کلمه‌ای اضافه کنید."
            }
        }
        ol class="search-results" {
            @for hit in hits {
                li { (result(input, hit)) }
            }
        }
    }
}

fn result(input: &str, hit: &SearchHit) -> Html {
    // `q` lets `search.js` highlight the words in the page; `#…` jumps to the
    // block even without JavaScript. A project path may already have `?page=`.
    let separator = if hit.path.contains('?') { '&' } else { '?' };
    let anchor = if hit.anchor.is_empty() {
        String::new()
    } else {
        format!("#{}", hit.anchor)
    };
    let href = format!(
        "{}{separator}q={}{anchor}",
        hit.path,
        urlencoding::encode(input),
    );

    html! {
        a class="search-hit" href=(href) {
            span class="search-place" {
                span class="search-tag" { (if hit.is_project { "پروژه" } else { "کتاب" }) }
                bdi { (hit.place) }
                @if hit.is_code {
                    span class="search-tag" { "کد" }
                }
                @if hit.in_original {
                    span class="search-tag" { "در متن انگلیسی" }
                }
            }
            @if hit.pieces.is_empty() {
                span class="search-hidden" {
                    "عبارت در کد این پروژه است؛ کد در صفحه‌ی پروژه پنهان است تا اول خودتان فکر کنید."
                }
            } @else if hit.is_code {
                code class="search-code" dir="ltr" { (marked(&hit.pieces)) }
            } @else {
                span class="search-text" dir="auto" { (marked(&hit.pieces)) }
            }
        }
    }
}

/// The text is escaped by maud; only `<mark>` is markup.
fn marked(pieces: &[Piece]) -> Html {
    html! {
        @for piece in pieces {
            @if piece.hit {
                mark { (piece.text) }
            } @else {
                (piece.text)
            }
        }
    }
}

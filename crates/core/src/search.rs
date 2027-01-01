//! The pure part of the search: no database, no HTML.
//!
//! 1. `plain_text` and `code_text` turn a Markdown block into the words the
//!    reader really sees.
//! 2. `fold` makes two spellings of the same word equal (upper and lower
//!    case, Arabic and Persian letters, Persian and English digits, …).
//! 3. `Query` says whether a text matches and how good the match is.
//! 4. `snippet` cuts the part of a text around a match, for the result list.

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use crate::code::split_hidden_segments;

/// Shorter queries match almost everything.
const MIN_QUERY_CHARS: usize = 2;
/// Longer queries are cut: nobody types more, and it keeps the work small.
pub const MAX_QUERY_CHARS: usize = 100;
/// At most this many words of a query are used.
const MAX_TERMS: usize = 8;

/// The text of a Markdown block without any mark: no `**`, no link address,
/// no heading `#`. `link_defs` are needed for `[text][label]` links.
pub fn plain_text(source: &str, link_defs: &str) -> String {
    let full = format!("{source}\n\n{link_defs}");
    let mut text = String::new();

    for event in Parser::new_ext(&full, Options::ENABLE_TABLES) {
        match event {
            Event::Text(t) | Event::Code(t) => text.push_str(&t),
            // A new line, list item or table cell must not glue two words.
            Event::SoftBreak
            | Event::HardBreak
            | Event::Start(Tag::Item)
            | Event::End(TagEnd::Paragraph | TagEnd::Item | TagEnd::TableCell) => text.push(' '),
            _ => {}
        }
    }

    text.trim().to_string()
}

/// The code of a code block, without the ``` lines. In Rust code the `# `
/// mark of hidden lines is removed, so the text is what the page shows.
pub fn code_text(source: &str) -> String {
    let mut code = String::new();
    let mut is_rust = false;

    for event in Parser::new(source) {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                is_rust = matches!(
                    kind,
                    pulldown_cmark::CodeBlockKind::Fenced(ref info) if info.starts_with("rust")
                );
            }
            Event::Text(t) => code.push_str(&t),
            _ => {}
        }
    }

    if is_rust {
        code = split_hidden_segments(&code)
            .into_iter()
            .map(|(_, text)| text)
            .collect();
    }

    code.trim_end().to_string()
}

/// One letter in its "search form". `None`: the letter is ignored.
fn fold_char(c: char) -> Option<char> {
    let folded = match c {
        // Zero-width non-joiner and joiner, tatweel and the short vowels:
        // people often type a word without them.
        '\u{200c}' | '\u{200d}' | '\u{0640}' | '\u{064b}'..='\u{065f}' | '\u{0670}' => {
            return None;
        }
        // Arabic letters that some keyboards type instead of the Persian ones.
        'ي' | 'ى' | 'ئ' => 'ی',
        'ك' => 'ک',
        'أ' | 'إ' | 'آ' => 'ا',
        'ؤ' => 'و',
        'ة' | 'ۀ' => 'ه',
        // Persian and Arabic digits.
        '۰'..='۹' => char::from(b'0' + (u32::from(c) - u32::from('۰')) as u8),
        '٠'..='٩' => char::from(b'0' + (u32::from(c) - u32::from('٠')) as u8),
        // Typographic quotes of the English book.
        '‘' | '’' => '\'',
        '“' | '”' => '"',
        _ => c.to_lowercase().next().unwrap_or(c),
    };

    Some(folded)
}

/// The search form of a text. Every run of white space becomes one space.
pub fn fold(text: &str) -> String {
    fold_with_offsets(text).0
}

/// Like `fold`, and also: for every byte of the folded text, the range of
/// bytes of `text` it came from. This is how a match is found again in the
/// original text, to highlight it.
fn fold_with_offsets(text: &str) -> (String, Vec<Range<usize>>) {
    let mut folded = String::with_capacity(text.len());
    let mut offsets = Vec::with_capacity(text.len());

    for (start, c) in text.char_indices() {
        let next = if c.is_whitespace() {
            // Skip a space at the start and a second space in a row.
            if folded.is_empty() || folded.ends_with(' ') {
                continue;
            }
            ' '
        } else {
            match fold_char(c) {
                Some(next) => next,
                None => continue,
            }
        };

        folded.push(next);
        offsets.extend(std::iter::repeat_n(
            start..start + c.len_utf8(),
            next.len_utf8(),
        ));
    }

    (folded, offsets)
}

pub fn without_spaces(text: &str) -> String {
    text.chars().filter(|c| *c != ' ').collect()
}

/// What the reader typed, ready to be compared with folded texts.
pub struct Query {
    /// The whole query.
    phrase: String,
    /// Its words.
    terms: Vec<String>,
    /// The phrase without spaces, for code.
    compact: String,
}

impl Query {
    /// `None` when there is too little to search for.
    pub fn new(input: &str) -> Option<Self> {
        let cut: String = input.chars().take(MAX_QUERY_CHARS).collect();
        let phrase = fold(&cut).trim_end().to_string();

        if phrase.chars().count() < MIN_QUERY_CHARS {
            return None;
        }

        let terms = phrase
            .split(' ')
            .take(MAX_TERMS)
            .map(str::to_string)
            .collect();

        let compact = without_spaces(&phrase);

        Some(Self {
            phrase,
            terms,
            compact,
        })
    }

    /// How well a folded text matches; `None` when it does not.
    ///
    /// The exact phrase is best. Otherwise every word must be somewhere in
    /// the text, in any order: people remember words, not sentences.
    pub fn score(&self, folded: &str) -> Option<u32> {
        if folded.contains(&self.phrase) {
            Some(100)
        } else if self.terms.iter().all(|term| folded.contains(term)) {
            Some(40)
        } else {
            None
        }
    }

    /// Like `score`, for code: spaces do not matter, so `fn main(){` finds
    /// `fn main() {`.
    pub fn score_code(&self, folded: &str) -> Option<u32> {
        self.score_code_compact(folded, &without_spaces(folded))
    }

    /// Like `score_code`, when `without_spaces(folded)` is already known, so it
    /// is not built again for every search.
    pub fn score_code_compact(&self, folded: &str, compact: &str) -> Option<u32> {
        self.score(folded)
            .or_else(|| compact.contains(&self.compact).then_some(70))
    }

    /// The parts of `text` to highlight, sorted and not overlapping.
    fn ranges(&self, text: &str) -> Vec<Range<usize>> {
        let (folded, offsets) = fold_with_offsets(text);

        // One letter words would color the whole text.
        let needles: Vec<&str> = if folded.contains(&self.phrase) {
            vec![&self.phrase]
        } else {
            self.terms
                .iter()
                .filter(|term| term.chars().count() >= MIN_QUERY_CHARS)
                .map(String::as_str)
                .collect()
        };

        let mut found: Vec<Range<usize>> = needles
            .iter()
            .flat_map(|needle| {
                folded
                    .match_indices(needle)
                    .map(|(at, part)| offsets[at].start..offsets[at + part.len() - 1].end)
            })
            .collect();
        found.sort_by_key(|range| range.start);

        let mut merged: Vec<Range<usize>> = Vec::new();

        for range in found {
            match merged.last_mut() {
                Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
                _ => merged.push(range),
            }
        }

        merged
    }
}

/// A part of a snippet; `hit` parts are the ones that matched.
#[derive(Debug, PartialEq)]
pub struct Piece {
    pub text: String,
    pub hit: bool,
}

/// Letters shown before the first match of a sentence.
const BEFORE: usize = 60;
/// The length of a sentence snippet.
const LENGTH: usize = 200;

/// The part of a sentence around the first match.
pub fn snippet(text: &str, query: &Query) -> Vec<Piece> {
    let ranges = query.ranges(text);
    let first = ranges.first().map_or(0, |range| range.start);

    // Go back `BEFORE` letters (not bytes: a Persian letter has two).
    let mut start = text[..first]
        .char_indices()
        .rev()
        .nth(BEFORE - 1)
        .map_or(0, |(at, _)| at);
    // Do not start in the middle of a word.
    if start > 0
        && let Some(space) = text[start..first].find(' ')
    {
        start += space + 1;
    }

    let mut end = text[start..]
        .char_indices()
        .nth(LENGTH)
        .map_or(text.len(), |(at, _)| start + at);
    if end < text.len()
        && let Some(space) = text[start..end].rfind(' ')
        && start + space > first
    {
        end = start + space;
    }

    pieces(text, start..end, &ranges)
}

/// The matching line of a code block, with the line before and after it.
pub fn code_snippet(code: &str, query: &Query) -> Vec<Piece> {
    let ranges = query.ranges(code);
    let first = ranges.first().map_or(0, |range| range.start);

    let line_start = |at: usize| code[..at].rfind('\n').map_or(0, |n| n + 1);
    let line_end = |at: usize| code[at..].find('\n').map_or(code.len(), |n| at + n);

    let mut start = line_start(first);
    if start > 0 {
        start = line_start(start - 1);
    }

    let mut end = line_end(first);
    if end < code.len() {
        end = line_end(end + 1);
    }

    pieces(code, start..end, &ranges)
}

/// Cuts `text[window]` at the borders of the matches. «…» shows that there
/// is more text.
fn pieces(text: &str, window: Range<usize>, ranges: &[Range<usize>]) -> Vec<Piece> {
    let plain = |text: &str| Piece {
        text: text.to_string(),
        hit: false,
    };
    let mut out = Vec::new();
    let mut at = window.start;

    if window.start > 0 {
        out.push(plain("… "));
    }

    for range in ranges {
        if range.start < at || range.end > window.end {
            continue;
        }

        if range.start > at {
            out.push(plain(&text[at..range.start]));
        }

        out.push(Piece {
            text: text[range.clone()].to_string(),
            hit: true,
        });
        at = range.end;
    }

    if at < window.end {
        out.push(plain(&text[at..window.end]));
    }

    if window.end < text.len() {
        out.push(plain(" …"));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(input: &str) -> Query {
        Query::new(input).expect("a query")
    }

    fn hits(pieces: &[Piece]) -> Vec<&str> {
        pieces
            .iter()
            .filter(|p| p.hit)
            .map(|p| p.text.as_str())
            .collect()
    }

    #[test]
    fn spelling_differences_do_not_matter() {
        assert_eq!(fold("مي‌شود  كتاب ۱۲"), "میشود کتاب 12");
        assert_eq!(fold("Ownership"), "ownership");
    }

    #[test]
    fn plain_text_has_no_marks() {
        let text = plain_text("## The **`match`** [operator][op]", "[op]: x.html");

        assert_eq!(text, "The match operator");
    }

    #[test]
    fn code_text_shows_hidden_lines_without_the_mark() {
        let text = code_text("```rust\n# fn main() {\nlet x = 5;\n# }\n```");

        assert_eq!(text, "fn main() {\nlet x = 5;\n}");
    }

    #[test]
    fn words_match_in_any_order() {
        let folded = fold("مالکیت مهم‌ترین ویژگی است");

        assert_eq!(query("ویژگی مالکیت").score(&folded), Some(40));
        assert_eq!(query("مالکیت مهمترین").score(&folded), Some(100));
        assert_eq!(query("مالکیت قرض").score(&folded), None);
    }

    #[test]
    fn spaces_do_not_matter_in_code() {
        let folded = fold("fn main() {\n    let x = 5;\n}");

        assert_eq!(query("main(){").score_code(&folded), Some(70));
        assert_eq!(query("main(){").score(&folded), None);
    }

    #[test]
    fn one_letter_is_not_a_query() {
        assert!(Query::new(" a ").is_none());
    }

    #[test]
    fn the_snippet_marks_the_original_spelling() {
        let pieces = snippet("این متن می‌شود خواند", &query("میشود"));

        assert_eq!(hits(&pieces), ["می‌شود"]);
    }

    #[test]
    fn a_long_text_is_cut_around_the_match() {
        let text = format!("{}needle {}", "کلمه ".repeat(100), "دیگر ".repeat(100));
        let pieces = snippet(&text, &query("needle"));
        let shown: String = pieces.iter().map(|p| p.text.as_str()).collect();

        assert!(shown.starts_with("… "));
        assert!(shown.ends_with(" …"));
        assert!(shown.chars().count() < 220);
        assert_eq!(hits(&pieces), ["needle"]);
    }

    #[test]
    fn a_code_snippet_has_three_lines() {
        let pieces = code_snippet("a\nb\nlet x;\nd\ne", &query("let x"));
        let shown: String = pieces.iter().map(|p| p.text.as_str()).collect();

        assert_eq!(shown, "… b\nlet x;\nd …");
    }
}

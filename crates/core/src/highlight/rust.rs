//! The Rust highlighter works in two steps:
//! 1. `lexer` cuts the code into tokens,
//! 2. `classify` gives every token a CSS class.
//!
//! `mutables` helps step 2: it finds which names are `mut` at each place.

mod classify;
mod lexer;
mod mutables;

use super::common::{emit, render_string};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Space,
    Comment,
    DocComment,
    Str,
    RawStr,
    Char,
    Number,
    Ident,
    Macro,
    Lifetime,
    Attribute,
    Punct,
}

struct Token {
    kind: Kind,
    text: String,
}

impl Token {
    /// Is this the single punctuation char `c`?
    fn is(&self, c: char) -> bool {
        self.kind == Kind::Punct && self.text.starts_with(c)
    }

    fn is_word(&self, word: &str) -> bool {
        self.kind == Kind::Ident && self.text == word
    }

    /// Whitespace and comments do not matter when we look at neighbors.
    fn is_trivia(&self) -> bool {
        matches!(self.kind, Kind::Space | Kind::Comment | Kind::DocComment)
    }
}

pub(super) fn highlight(code: &str) -> String {
    let tokens = lexer::lex(code);
    let classes = classify::classify(&tokens);
    let mut out = String::with_capacity(code.len() * 3);

    for (token, class) in tokens.iter().zip(classes) {
        if token.kind == Kind::Str {
            render_string(&mut out, &token.text, true);
        } else {
            emit(&mut out, class, &token.text);
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many times `word` got exactly the class `class`.
    fn count(html: &str, class: &str, word: &str) -> usize {
        html.matches(&format!("<span class=\"{class}\">{word}</span>"))
            .count()
    }

    #[test]
    fn underline_stops_when_the_name_is_shadowed() {
        let html = highlight(
            "loop {
                let mut guess = String::new();
                read(&mut guess);
                let guess: u32 = match guess.trim().parse() {
                    Ok(num) => num,
                };
                guess.cmp(&secret);
            }",
        );

        // `let mut guess`, `&mut guess` and `guess.trim()`, nothing after.
        assert_eq!(count(&html, "hl-mu", "guess"), 3);
    }

    #[test]
    fn underline_stays_inside_its_block() {
        let html = highlight("fn a(mut x: u8) { x += 1; } fn b(x: u8) { x; }");

        assert_eq!(count(&html, "hl-mu", "x"), 2);
    }

    #[test]
    fn if_let_binding_lives_only_in_its_block() {
        let html = highlight("if let Some(mut v) = opt { v += 1; } v;");

        assert_eq!(count(&html, "hl-mu", "v"), 2);
    }

    #[test]
    fn enums_variants_and_trait_methods() {
        let html = highlight("match a.cmp(&b) { Ordering::Less => Ok(a.trim()) }");

        assert_eq!(count(&html, "hl-en", "Ordering"), 1);
        assert_eq!(count(&html, "hl-ev", "Less"), 1);
        assert_eq!(count(&html, "hl-ev", "Ok"), 1);
        assert_eq!(count(&html, "hl-tm", "cmp"), 1);
        assert_eq!(count(&html, "hl-fc", "trim"), 1);
    }
}

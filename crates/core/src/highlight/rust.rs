//! The Rust highlighter works in two steps:
//! 1. `lexer` cuts the code into tokens,
//! 2. `classify` gives every token a CSS class.

mod classify;
mod lexer;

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

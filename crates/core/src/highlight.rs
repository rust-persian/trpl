//! A tiny syntax highlighter for the code blocks of the book.
//!
//! It does not build a syntax tree. It cuts the code into tokens
//! (comments, strings, numbers, words, symbols) and gives every token a
//! CSS class such as `hl-k` (keyword). The colors live in
//! `static/css/highlight.css`.
//!
//! Every language has its own file inside `highlight/`.

mod common;
mod console;
mod rust;
mod shell;
mod toml;

pub use common::escape_into;

/// The languages we know how to color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Rust,
    Toml,
    Shell,
    Console,
    Plain,
}

impl Lang {
    /// Finds the language in a fence info string such as `rust,ignore`.
    pub fn from_info(info: &str) -> Self {
        for part in info.split(',') {
            match part.trim() {
                "rust" => return Self::Rust,
                "toml" => return Self::Toml,
                "sh" | "bash" | "shell" => return Self::Shell,
                "console" => return Self::Console,
                _ => {}
            }
        }

        Self::Plain
    }
}

/// Turns code into HTML with `<span class="hl-…">` around the tokens.
/// The text is HTML-escaped, so the result can go straight into `<code>`.
pub fn highlight(lang: Lang, code: &str) -> String {
    match lang {
        Lang::Rust => rust::highlight(code),
        Lang::Toml => toml::highlight(code),
        Lang::Shell => shell::highlight(code),
        Lang::Console => console::highlight(code),
        Lang::Plain => {
            let mut out = String::with_capacity(code.len());
            escape_into(&mut out, code);
            out
        }
    }
}

//! Step 1: cut the code into tokens.

use super::{Kind, Token};
use crate::highlight::common::{at, is_ident_char, is_ident_start, quoted_end, scan, slice};

pub(super) fn lex(code: &str) -> Vec<Token> {
    let chars: Vec<char> = code.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let (kind, end) = next_token(&chars, i);

        tokens.push(Token {
            kind,
            text: slice(&chars, i, end),
        });
        i = end;
    }

    tokens
}

/// Reads one token that starts at `i`. Returns its kind and the index
/// where it ends. The end is always greater than `i`.
fn next_token(chars: &[char], i: usize) -> (Kind, usize) {
    let c = chars[i];
    let next = at(chars, i + 1);

    if c.is_whitespace() {
        return (Kind::Space, scan(chars, i, char::is_whitespace));
    }

    if c == '/' && next == Some('/') {
        let is_doc = matches!(at(chars, i + 2), Some('/' | '!')) && at(chars, i + 3) != Some('/');
        let kind = if is_doc {
            Kind::DocComment
        } else {
            Kind::Comment
        };

        return (kind, scan(chars, i, |c| c != '\n'));
    }

    if c == '/' && next == Some('*') {
        return (Kind::Comment, block_comment_end(chars, i));
    }

    if c == '#' {
        let open = if next == Some('!') { i + 2 } else { i + 1 };

        if at(chars, open) == Some('[') {
            return (Kind::Attribute, bracket_end(chars, open));
        }
    }

    if (c == 'r' || c == 'b')
        && let Some(found) = prefixed_string(chars, i)
    {
        return found;
    }

    if c == '"' {
        return (Kind::Str, quoted_end(chars, i));
    }

    if c == '\'' {
        if let Some(end) = char_end(chars, i) {
            return (Kind::Char, end);
        }

        if next.is_some_and(is_ident_start) {
            return (Kind::Lifetime, scan(chars, i + 1, is_ident_char));
        }

        return (Kind::Punct, i + 1);
    }

    if c.is_ascii_digit() {
        return (Kind::Number, number_end(chars, i));
    }

    if is_ident_start(c) {
        let end = scan(chars, i, is_ident_char);
        let is_macro = at(chars, end) == Some('!')
            && matches!(at(chars, end + 1), Some('(' | '[' | '{' | ' ' | '\n'));

        // `println!` is one token, including the `!`.
        return if is_macro {
            (Kind::Macro, end + 1)
        } else {
            (Kind::Ident, end)
        };
    }

    (Kind::Punct, i + 1)
}

/// End of a (nested) `/* … */` comment.
fn block_comment_end(chars: &[char], start: usize) -> usize {
    let mut depth = 0_u32;
    let mut i = start;

    while i < chars.len() {
        if at(chars, i) == Some('/') && at(chars, i + 1) == Some('*') {
            depth += 1;
            i += 2;
        } else if at(chars, i) == Some('*') && at(chars, i + 1) == Some('/') {
            depth = depth.saturating_sub(1);
            i += 2;

            if depth == 0 {
                return i;
            }
        } else {
            i += 1;
        }
    }

    chars.len()
}

/// End of an attribute: the `]` that closes the `[` at `open`.
fn bracket_end(chars: &[char], open: usize) -> usize {
    let mut depth = 0_u32;

    for (offset, &c) in chars[open..].iter().enumerate() {
        match c {
            '[' => depth += 1,
            ']' => {
                depth = depth.saturating_sub(1);

                if depth == 0 {
                    return open + offset + 1;
                }
            }
            _ => {}
        }
    }

    chars.len()
}

/// Handles `r"…"`, `r#"…"#`, `b"…"`, `b'…'` and `br"…"`.
/// Returns `None` when the word is just an identifier like `reader`.
fn prefixed_string(chars: &[char], start: usize) -> Option<(Kind, usize)> {
    let byte = at(chars, start) == Some('b');
    let mut i = if byte { start + 1 } else { start };

    if at(chars, i) == Some('r') {
        i += 1;

        let quote = scan(chars, i, |c| c == '#');
        let hashes = quote - i;

        if at(chars, quote) != Some('"') {
            return None;
        }

        // The string ends at a `"` followed by the same number of `#`.
        let mut j = quote + 1;

        while j < chars.len() {
            let closes = chars[j] == '"' && (1..=hashes).all(|k| at(chars, j + k) == Some('#'));

            if closes {
                return Some((Kind::RawStr, j + 1 + hashes));
            }

            j += 1;
        }

        return Some((Kind::RawStr, chars.len()));
    }

    if !byte {
        return None;
    }

    match at(chars, i) {
        Some('"') => Some((Kind::Str, quoted_end(chars, i))),
        Some('\'') => char_end(chars, i).map(|end| (Kind::Char, end)),
        _ => None,
    }
}

/// End of a char literal (`'a'`, `'\n'`). Returns `None` for a lifetime.
fn char_end(chars: &[char], start: usize) -> Option<usize> {
    if at(chars, start + 1) == Some('\\') {
        let close = scan(chars, start + 3, |c| c != '\'');

        return Some((close + 1).min(chars.len()));
    }

    if at(chars, start + 2) == Some('\'') && at(chars, start + 1) != Some('\'') {
        Some(start + 3)
    } else {
        None
    }
}

/// End of a number, including its suffix (`10_000u32`, `0xff`, `2.5e-3`).
fn number_end(chars: &[char], start: usize) -> usize {
    let hex = at(chars, start) == Some('0') && matches!(at(chars, start + 1), Some('x' | 'X'));
    let mut i = start;

    while let Some(c) = at(chars, i) {
        let fraction = c == '.' && at(chars, i + 1).is_some_and(|d| d.is_ascii_digit());
        let exponent_sign =
            matches!(c, '+' | '-') && !hex && matches!(at(chars, i - 1), Some('e' | 'E'));

        if c.is_ascii_alphanumeric() || c == '_' || fraction || exponent_sign {
            i += 1;
        } else {
            break;
        }
    }

    i
}

//! Step 2: give every token a CSS class.

use super::{Kind, Token};
use std::collections::HashSet;

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
    "where", "while",
];

const PRIMITIVES: &[&str] = &[
    "bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64",
    "u128", "usize", "f32", "f64",
];

const TRAITS: &[&str] = &[
    "Debug",
    "Display",
    "Clone",
    "Copy",
    "PartialEq",
    "Eq",
    "PartialOrd",
    "Ord",
    "Hash",
    "Default",
    "Iterator",
    "IntoIterator",
    "From",
    "Into",
    "Drop",
    "Deref",
    "DerefMut",
    "Fn",
    "FnMut",
    "FnOnce",
    "Send",
    "Sync",
    "Sized",
    "AsRef",
    "ToString",
    "Add",
    "Sub",
    "Mul",
    "Div",
    "Neg",
    "Index",
    "Read",
    "Write",
    "BufRead",
    "Error",
    "Future",
    "Borrow",
    "ToOwned",
    "Any",
    "TryFrom",
    "TryInto",
    "FromStr",
    "FromIterator",
    "Extend",
];

const VARIANTS: &[&str] = &["Some", "None", "Ok", "Err"];

/// Returns one class per token (an empty string means "no colour").
pub(super) fn classify(tokens: &[Token]) -> Vec<&'static str> {
    let mutable = mutable_names(tokens);
    let mut stack: Vec<char> = Vec::new();
    let mut classes = Vec::with_capacity(tokens.len());

    for (i, token) in tokens.iter().enumerate() {
        let class = match token.kind {
            Kind::Comment => "hl-c",
            Kind::DocComment => "hl-dc",
            Kind::RawStr | Kind::Char => "hl-s",
            Kind::Number => "hl-n",
            Kind::Macro => "hl-m",
            Kind::Lifetime => "hl-lt",
            Kind::Attribute => "hl-a",
            Kind::Ident => {
                let in_braces = stack.last() == Some(&'{');

                ident_class(tokens, i, in_braces, &mutable)
            }
            Kind::Punct => {
                // Remember which `(`, `[` or `{` we are inside.
                match token.text.chars().next() {
                    Some(open @ ('(' | '[' | '{')) => stack.push(open),
                    Some(')' | ']' | '}') => {
                        stack.pop();
                    }
                    _ => {}
                }

                ""
            }
            // Strings are coloured by `render_string`.
            Kind::Space | Kind::Str => "",
        };

        classes.push(class);
    }

    classes
}

fn ident_class(
    tokens: &[Token],
    i: usize,
    in_braces: bool,
    mutable: &HashSet<&str>,
) -> &'static str {
    let word = tokens[i].text.as_str();

    if KEYWORDS.contains(&word) || PRIMITIVES.contains(&word) {
        return "hl-k";
    }

    match prev_word(tokens, i) {
        Some("fn") => return "hl-f",
        Some("trait") => return "hl-tp",
        Some("struct" | "enum" | "union" | "type") => return "hl-t",
        _ => {}
    }

    if word.starts_with(char::is_uppercase) {
        return capitalized_class(tokens, i, word);
    }

    // `name(` or `name::<T>(` is a call.
    let is_call = is_punct_at(tokens, i + 1, '(')
        || (is_path_sep(tokens, i + 1) && is_punct_at(tokens, i + 3, '<'));

    if is_call {
        "hl-fc"
    } else if is_path_sep(tokens, i + 1) {
        // `std::` or `io::` is a crate or module name.
        "hl-cr"
    } else if after_dot(tokens, i) || is_field_label(tokens, i, in_braces) {
        "hl-p"
    } else if mutable.contains(word) {
        "hl-mu"
    } else {
        ""
    }
}

/// Words that start with a capital: types, traits, variants, constants.
fn capitalized_class(tokens: &[Token], i: usize, word: &str) -> &'static str {
    let is_constant = word.len() > 1
        && word
            .chars()
            .all(|c| c.is_uppercase() || c.is_ascii_digit() || c == '_');

    if is_constant {
        return "hl-const";
    }

    if VARIANTS.contains(&word) || follows_type_path(tokens, i) {
        return "hl-ev";
    }

    if TRAITS.contains(&word) || is_trait_position(tokens, i) {
        return "hl-tp";
    }

    "hl-t"
}

/// `Message::Quit`: a capital word after `Type::` is an enum variant.
fn follows_type_path(tokens: &[Token], i: usize) -> bool {
    if i < 3 || !tokens[i - 1].is(':') || !tokens[i - 2].is(':') {
        return false;
    }

    let owner = &tokens[i - 3];

    owner.kind == Kind::Ident && owner.text.starts_with(char::is_uppercase)
}

/// `dyn Summary`, `impl Summary for …` and `&impl Summary` name a trait.
/// `impl Point {` names a type.
fn is_trait_position(tokens: &[Token], i: usize) -> bool {
    match prev_word(tokens, i) {
        Some("dyn") => true,
        Some("impl") => {
            let opens_type =
                next_sig(tokens, i).is_some_and(|n| tokens[n].is('{') || tokens[n].is('<'));

            !opens_type
        }
        _ => false,
    }
}

/// `x.field` is a field, but `0..x` is a range.
fn after_dot(tokens: &[Token], i: usize) -> bool {
    let Some(dot) = prev_sig(tokens, i) else {
        return false;
    };

    tokens[dot].is('.') && !(dot > 0 && tokens[dot - 1].is('.'))
}

/// `name:` right after `{` or `,` inside braces is a struct field, both
/// in a definition and in a literal (`User { email: … }`).
fn is_field_label(tokens: &[Token], i: usize, in_braces: bool) -> bool {
    let after_separator = prev_is(tokens, i, '{')
        || prev_is(tokens, i, ',')
        || prev_is(tokens, i, ')')
        || prev_word(tokens, i) == Some("pub");

    in_braces
        && after_separator
        && is_punct_at(tokens, i + 1, ':')
        && !is_punct_at(tokens, i + 2, ':')
}

/// Names declared as `mut` (`let mut x`, `|mut acc|`). `&mut x` does not
/// count: it only borrows. RustRover underlines these names.
fn mutable_names(tokens: &[Token]) -> HashSet<&str> {
    let mut names = HashSet::new();

    for (i, token) in tokens.iter().enumerate() {
        if !token.is_word("mut") {
            continue;
        }

        let Some(next) = next_sig(tokens, i) else {
            continue;
        };

        let name = &tokens[next];
        let is_binding = name.kind == Kind::Ident
            && name
                .text
                .starts_with(|c: char| c.is_lowercase() || c == '_');
        let is_borrow = prev_sig(tokens, i).is_some_and(|p| {
            tokens[p].is('&') || tokens[p].is('*') || tokens[p].kind == Kind::Lifetime
        });

        if is_binding && !is_borrow {
            names.insert(name.text.as_str());
        }
    }

    names
}

// ----- helpers to look at neighbour tokens -----

/// Index of the closest earlier token that is not whitespace or a comment.
fn prev_sig(tokens: &[Token], i: usize) -> Option<usize> {
    (0..i).rev().find(|&j| !tokens[j].is_trivia())
}

fn next_sig(tokens: &[Token], i: usize) -> Option<usize> {
    (i + 1..tokens.len()).find(|&j| !tokens[j].is_trivia())
}

/// The previous significant token, if it is a word.
fn prev_word(tokens: &[Token], i: usize) -> Option<&str> {
    let token = &tokens[prev_sig(tokens, i)?];

    (token.kind == Kind::Ident).then_some(token.text.as_str())
}

fn prev_is(tokens: &[Token], i: usize, c: char) -> bool {
    prev_sig(tokens, i).is_some_and(|p| tokens[p].is(c))
}

/// Is the token at `index` exactly the punctuation char `c`?
fn is_punct_at(tokens: &[Token], index: usize, c: char) -> bool {
    tokens.get(index).is_some_and(|t| t.is(c))
}

/// Are the tokens at `i` and `i + 1` the two colons of `::`?
fn is_path_sep(tokens: &[Token], i: usize) -> bool {
    is_punct_at(tokens, i, ':') && is_punct_at(tokens, i + 1, ':')
}

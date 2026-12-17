//! A tiny syntax highlighter for the code blocks of the book.
//!
//! It does not build a syntax tree. It cuts the code into tokens
//! (comments, strings, numbers, words, symbols) and gives every token a
//! CSS class such as `hl-k` (keyword). The colours live in
//! `static/css/highlight.css`.

use std::collections::HashSet;

/// The languages we know how to colour.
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
        Lang::Rust => rust(code),
        Lang::Toml => toml(code),
        Lang::Shell => shell(code),
        Lang::Console => console(code),
        Lang::Plain => {
            let mut out = String::with_capacity(code.len());
            escape_into(&mut out, code);
            out
        }
    }
}

// ---------------------------------------------------------------------
// Small helpers shared by every language
// ---------------------------------------------------------------------

/// Appends `text` to `out`, escaping the characters HTML cares about.
pub fn escape_into(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

fn escape_char(out: &mut String, c: char) {
    escape_into(out, c.encode_utf8(&mut [0; 4]));
}

/// Appends `text` wrapped in `<span class="class">`.
/// An empty class means "no colour", so only the escaped text is written.
fn emit(out: &mut String, class: &str, text: &str) {
    if text.is_empty() {
        return;
    }

    if class.is_empty() {
        escape_into(out, text);
        return;
    }

    out.push_str("<span class=\"");
    out.push_str(class);
    out.push_str("\">");
    escape_into(out, text);
    out.push_str("</span>");
}

/// The char at `i`, or `None` past the end (so we never panic).
fn at(chars: &[char], i: usize) -> Option<char> {
    chars.get(i).copied()
}

/// Returns the first index at or after `start` where `keep` is false.
fn scan(chars: &[char], start: usize, keep: impl Fn(char) -> bool) -> usize {
    let mut end = start;

    while end < chars.len() && keep(chars[end]) {
        end += 1;
    }

    end
}

fn slice(chars: &[char], start: usize, end: usize) -> String {
    chars[start..end].iter().collect()
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// End of a quoted string that starts at `start` (a `"` or `'`).
/// Backslash escapes are only honoured inside double quotes.
fn quoted_end(chars: &[char], start: usize) -> usize {
    let quote = chars[start];
    let mut i = start + 1;

    while i < chars.len() {
        if chars[i] == '\\' && quote == '"' {
            i += 2;
        } else if chars[i] == quote {
            return i + 1;
        } else {
            i += 1;
        }
    }

    chars.len()
}

/// Emits a string literal. Escapes (`\n`) get their own colour and, when
/// `placeholders` is true, so do format placeholders (`{}`, `{name}`, `{:?}`).
fn render_string(out: &mut String, text: &str, placeholders: bool) {
    let chars: Vec<char> = text.chars().collect();
    let mut plain = String::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        // `{{` is a literal brace, not a placeholder.
        if placeholders && c == '{' && at(&chars, i + 1) == Some('{') {
            plain.push_str("{{");
            i += 2;
            continue;
        }

        let special = match c {
            '\\' => escape_end(&chars, i),
            '{' if placeholders => placeholder_end(&chars, i),
            _ => None,
        };

        if let Some(end) = special {
            emit(out, "hl-s", &plain);
            plain.clear();
            emit(out, "hl-se", &slice(&chars, i, end));
            i = end;
        } else {
            plain.push(c);
            i += 1;
        }
    }

    emit(out, "hl-s", &plain);
}

/// End of an escape such as `\n`, `\x41` or `\u{1F600}` that starts at `i`.
fn escape_end(chars: &[char], i: usize) -> Option<usize> {
    let end = match at(chars, i + 1)? {
        'x' => i + 4,
        'u' if at(chars, i + 2) == Some('{') => scan(chars, i + 2, |c| c != '}') + 1,
        _ => i + 2,
    };

    Some(end.min(chars.len()))
}

/// End of a placeholder such as `{}` or `{:>5}` that starts at `i`.
fn placeholder_end(chars: &[char], i: usize) -> Option<usize> {
    let close = scan(chars, i + 1, |c| {
        !c.is_whitespace() && !matches!(c, '{' | '}' | '"' | '\\')
    });

    if at(chars, close) == Some('}') && close - i <= 24 {
        Some(close + 1)
    } else {
        None
    }
}

/// Emits a `#` comment up to the end of the line, then the line break.
fn comment_to_end(out: &mut String, rest: &str) {
    let text = rest.trim_end_matches(['\r', '\n']);

    emit(out, "hl-c", text);
    escape_into(out, &rest[text.len()..]);
}

// ---------------------------------------------------------------------
// Rust
// ---------------------------------------------------------------------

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

    /// Whitespace and comments do not matter when we look at neighbours.
    fn is_trivia(&self) -> bool {
        matches!(self.kind, Kind::Space | Kind::Comment | Kind::DocComment)
    }
}

fn rust(code: &str) -> String {
    let tokens = lex_rust(code);
    let classes = classify_rust(&tokens);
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

// ----- step 1: cut the code into tokens -----

fn lex_rust(code: &str) -> Vec<Token> {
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

// ----- step 2: give every token a class -----

/// Returns one class per token (an empty string means "no colour").
fn classify_rust(tokens: &[Token]) -> Vec<&'static str> {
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

// ---------------------------------------------------------------------
// TOML
// ---------------------------------------------------------------------

fn toml(code: &str) -> String {
    let mut out = String::with_capacity(code.len() * 2);

    for line in code.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let is_header = trimmed.starts_with('[') && !trimmed.contains(['=', '"']);

        if is_header {
            toml_header(&mut out, line);
        } else {
            toml_values(&mut out, line);
        }
    }

    out
}

/// A table header such as `[dependencies]` or `[[bin]]`.
fn toml_header(out: &mut String, line: &str) {
    let cut = line.find('#').unwrap_or(line.len());
    let (head, comment) = line.split_at(cut);

    let lead = &head[..head.len() - head.trim_start().len()];
    let tail = &head[head.trim_end().len()..];

    escape_into(out, lead);
    emit(out, "hl-k", head.trim());
    escape_into(out, tail);
    comment_to_end(out, comment);
}

/// Any other line: `key = value`, array items, comments.
fn toml_values(out: &mut String, line: &str) {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        if c == '#' {
            comment_to_end(out, &slice(&chars, i, chars.len()));
            return;
        }

        if c == '"' || c == '\'' {
            let end = quoted_end(&chars, i);

            render_string(out, &slice(&chars, i, end), false);
            i = end;
        } else if c.is_ascii_digit() {
            let end = scan(&chars, i, |c| {
                c.is_ascii_alphanumeric() || c == '_' || c == '.'
            });

            emit(out, "hl-n", &slice(&chars, i, end));
            i = end;
        } else if is_ident_start(c) {
            let end = scan(&chars, i, |c| is_ident_char(c) || c == '-');
            let word = slice(&chars, i, end);

            emit(out, toml_word_class(&chars, end, &word), &word);
            i = end;
        } else {
            escape_char(out, c);
            i += 1;
        }
    }
}

/// A word followed by `=` is a key; `true` and `false` are keywords.
fn toml_word_class(chars: &[char], end: usize, word: &str) -> &'static str {
    let next = scan(chars, end, |c| c == ' ' || c == '\t');

    if at(chars, next) == Some('=') {
        "hl-p"
    } else if matches!(word, "true" | "false") {
        "hl-k"
    } else {
        ""
    }
}

// ---------------------------------------------------------------------
// Shell (sh, bash)
// ---------------------------------------------------------------------

/// A shell snippet. Every line is a command; a leading `$ ` is the prompt.
fn shell(code: &str) -> String {
    let mut out = String::with_capacity(code.len() * 2);

    for line in code.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);

        shell_command(&mut out, body);
        escape_into(&mut out, &line[body.len()..]);
    }

    out
}

/// One command line, with an optional `$ ` prompt in front.
fn shell_command(out: &mut String, line: &str) {
    let trimmed = line.trim_start();

    match trimmed.strip_prefix("$ ") {
        Some(command) => {
            escape_into(out, &line[..line.len() - trimmed.len()]);
            emit(out, "hl-pr", "$");
            out.push(' ');
            shell_words(out, command);
        }
        None => shell_words(out, line),
    }
}

fn shell_words(out: &mut String, line: &str) {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    // The first word of a command (after `|`, `&&`, `;`) is the program.
    let mut command_next = true;

    while i < chars.len() {
        let c = chars[i];

        if c.is_whitespace() {
            let end = scan(&chars, i, char::is_whitespace);

            escape_into(out, &slice(&chars, i, end));
            i = end;
        } else if c == '#' {
            emit(out, "hl-c", &slice(&chars, i, chars.len()));
            i = chars.len();
        } else if c == '"' || c == '\'' {
            let end = quoted_end(&chars, i);

            emit(out, "hl-s", &slice(&chars, i, end));
            i = end;
        } else if c == '$' {
            let end = variable_end(&chars, i);

            emit(out, "hl-v", &slice(&chars, i, end));
            i = end;
        } else if matches!(c, '|' | '&' | ';' | '(' | ')' | '<' | '>') {
            if matches!(c, '|' | '&' | ';') {
                command_next = true;
            }

            escape_char(out, c);
            i += 1;
        } else {
            let end = scan(&chars, i, |c| {
                !c.is_whitespace()
                    && !matches!(
                        c,
                        '|' | '&' | ';' | '(' | ')' | '<' | '>' | '"' | '\'' | '$'
                    )
            });
            let word = slice(&chars, i, end);

            let class = if word.starts_with('-') {
                "hl-opt"
            } else if command_next && !word.contains('=') {
                // `FOO=bar cargo run`: the assignment is not the program.
                command_next = false;
                "hl-fc"
            } else {
                ""
            };

            emit(out, class, &word);
            i = end;
        }
    }
}

/// End of `$NAME` or `${NAME}`.
fn variable_end(chars: &[char], start: usize) -> usize {
    if at(chars, start + 1) == Some('{') {
        let close = scan(chars, start + 1, |c| c != '}');

        return (close + 1).min(chars.len());
    }

    scan(chars, start + 1, is_ident_char)
}

// ---------------------------------------------------------------------
// Console (a terminal session: commands plus their output)
// ---------------------------------------------------------------------

const CARGO_STATUS: &[&str] = &[
    "Compiling",
    "Finished",
    "Running",
    "Downloaded",
    "Downloading",
    "Updating",
    "Blocking",
    "Adding",
    "Locking",
    "Checking",
    "Created",
    "Fresh",
    "Installing",
    "Installed",
    "Packaging",
    "Documenting",
    "Doc-tests",
];

fn console(code: &str) -> String {
    let mut out = String::with_capacity(code.len() * 2);
    // Colour of the diagnostic we are inside: `^^^^` markers use it.
    let mut level = "hl-err";

    for line in code.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);

        if body.trim_start().starts_with("$ ") {
            shell_command(&mut out, body);
        } else {
            console_output(&mut out, body, &mut level);
        }

        escape_into(&mut out, &line[body.len()..]);
    }

    out
}

/// One line of command output (compiler messages, cargo status, tests).
fn console_output(out: &mut String, line: &str, level: &mut &'static str) {
    let trimmed = line.trim_start();

    escape_into(out, &line[..line.len() - trimmed.len()]);

    if let Some((class, len)) = diagnostic_head(trimmed) {
        *level = class;
        emit(out, class, &trimmed[..len]);
        escape_into(out, &trimmed[len..]);
    } else if let Some(rest) = trimmed.strip_prefix("-->") {
        emit(out, "hl-gut", "-->");
        escape_into(out, rest);
    } else if let Some(len) = gutter_len(trimmed) {
        emit(out, "hl-gut", &trimmed[..len]);
        source_line(out, &trimmed[len..], level);
    } else if let Some((prefix, word)) = note_head(trimmed) {
        emit(out, "hl-gut", &trimmed[..prefix]);
        emit(out, "hl-note", &trimmed[prefix..prefix + word]);
        escape_into(out, &trimmed[prefix + word..]);
    } else if let Some((word, rest)) = cargo_status(trimmed) {
        emit(out, "hl-ok", word);
        escape_into(out, rest);
    } else if let Some(start) = test_status(trimmed) {
        let (head, tail) = trimmed.split_at(start);
        let word_len = tail
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(tail.len());
        let class = match &tail[..word_len] {
            "ok" => "hl-ok",
            "FAILED" => "hl-err",
            _ => "hl-warn",
        };

        escape_into(out, head);
        emit(out, class, &tail[..word_len]);
        escape_into(out, &tail[word_len..]);
    } else if trimmed.starts_with("thread '")
        && let Some(pos) = trimmed.find("panicked")
    {
        escape_into(out, &trimmed[..pos]);
        emit(out, "hl-err", "panicked");
        escape_into(out, &trimmed[pos + "panicked".len()..]);
    } else {
        escape_into(out, trimmed);
    }
}

/// `error[E0382]:` or `warning:` at the start of a line.
/// Returns the colour class and the length of that head.
fn diagnostic_head(line: &str) -> Option<(&'static str, usize)> {
    let (word, class) = if line.starts_with("error") {
        ("error", "hl-err")
    } else if line.starts_with("warning") {
        ("warning", "hl-warn")
    } else {
        return None;
    };

    let rest = &line[word.len()..];
    let code_len = if rest.starts_with('[') {
        rest.find(']').map_or(0, |pos| pos + 1)
    } else {
        0
    };

    if rest[code_len..].starts_with(':') {
        Some((class, word.len() + code_len + 1))
    } else {
        None
    }
}

/// Length of the gutter of a compiler snippet line: `2 |` or just `|`.
fn gutter_len(line: &str) -> Option<usize> {
    let after_digits = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let after_space = after_digits.trim_start();

    if after_space.starts_with('|') {
        Some(line.len() - after_space.len() + 1)
    } else {
        None
    }
}

/// The text after the gutter: a source line or a marker line (`^^^ label`).
fn source_line(out: &mut String, rest: &str, level: &str) {
    let code = rest.trim_start();

    escape_into(out, &rest[..rest.len() - code.len()]);

    match code.chars().next() {
        Some('^') => emit(out, level, code),
        Some('-') => emit(out, "hl-info", code),
        Some('+') => emit(out, "hl-ok", code),
        _ => out.push_str(&rust(code)),
    }
}

/// `note:` or `help:` (optionally after `= `).
/// Returns the length of the `= ` prefix and of the word.
fn note_head(line: &str) -> Option<(usize, usize)> {
    let prefix = if line.starts_with("= ") { 2 } else { 0 };
    let rest = &line[prefix..];

    for word in ["note:", "help:"] {
        if rest.starts_with(word) {
            return Some((prefix, word.len()));
        }
    }

    None
}

/// `   Compiling demo v0.1.0`: returns the status word and the rest.
fn cargo_status(line: &str) -> Option<(&str, &str)> {
    let (word, _) = line.split_once(' ')?;

    if CARGO_STATUS.contains(&word) {
        Some((word, &line[word.len()..]))
    } else {
        None
    }
}

/// Where the result word starts in `test it_works ... ok` and in
/// `test result: ok. 1 passed`.
fn test_status(line: &str) -> Option<usize> {
    if let Some(rest) = line.strip_prefix("test result: ") {
        return Some(line.len() - rest.len());
    }

    if line.starts_with("test ") {
        return line.rfind(" ... ").map(|pos| pos + 5);
    }

    None
}

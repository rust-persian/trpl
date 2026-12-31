//! Small helpers shared by every language.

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

pub(super) fn escape_char(out: &mut String, c: char) {
    escape_into(out, c.encode_utf8(&mut [0; 4]));
}

/// Appends `text` wrapped in `<span class="class">`.
/// An empty class means "no color", so only the escaped text is written.
pub(super) fn emit(out: &mut String, class: &str, text: &str) {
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
pub(super) fn at(chars: &[char], i: usize) -> Option<char> {
    chars.get(i).copied()
}

/// Returns the first index at or after `start` where `keep` is false.
pub(super) fn scan(chars: &[char], start: usize, keep: impl Fn(char) -> bool) -> usize {
    let mut end = start;

    while end < chars.len() && keep(chars[end]) {
        end += 1;
    }

    end
}

pub(super) fn slice(chars: &[char], start: usize, end: usize) -> String {
    chars[start..end].iter().collect()
}

pub(super) fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

pub(super) fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// End of a quoted string that starts at `start` (a `"` or `'`).
/// Backslash escapes are only honored inside double quotes.
pub(super) fn quoted_end(chars: &[char], start: usize) -> usize {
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

/// Emits a string literal. Escapes (`\n`) get their own color and, when
/// `placeholders` is true, format placeholders are colored too, see
/// `render_placeholder`.
pub(super) fn render_string(out: &mut String, text: &str, placeholders: bool) {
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

            let token = slice(&chars, i, end);

            if c == '{' {
                render_placeholder(out, &token);
            } else {
                emit(out, "hl-se", &token);
            }

            i = end;
        } else {
            plain.push(c);
            i += 1;
        }
    }

    emit(out, "hl-s", &plain);
}

/// Colors a placeholder like RustRover does: the braces and the format spec
/// (`:?`, `:>5`) get the escape color, but the name inside (`guess` in
/// `{guess}`) keeps the normal text color of the code block.
fn render_placeholder(out: &mut String, placeholder: &str) {
    // `{` and `}` are one byte each, so this cut is always valid.
    let inner = &placeholder[1..placeholder.len() - 1];
    let (name, spec) = inner.split_at(inner.find(':').unwrap_or(inner.len()));

    // `{}` and `{:?}` have no name: one span is enough.
    if name.is_empty() {
        emit(out, "hl-se", placeholder);
        return;
    }

    emit(out, "hl-se", "{");
    emit(out, "", name);
    emit(out, "hl-se", &format!("{spec}}}"));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered(literal: &str) -> String {
        let mut out = String::new();
        render_string(&mut out, literal, true);

        out
    }

    #[test]
    fn placeholder_name_keeps_the_normal_color() {
        assert_eq!(
            rendered(r#""You guessed: {guess}""#),
            concat!(
                r#"<span class="hl-s">&quot;You guessed: </span>"#,
                r#"<span class="hl-se">{</span>"#,
                "guess",
                r#"<span class="hl-se">}</span>"#,
                r#"<span class="hl-s">&quot;</span>"#,
            )
        );
    }

    #[test]
    fn format_spec_has_the_brace_color() {
        assert_eq!(
            rendered(r#""{total:>5}""#),
            concat!(
                r#"<span class="hl-s">&quot;</span>"#,
                r#"<span class="hl-se">{</span>"#,
                "total",
                r#"<span class="hl-se">:&gt;5}</span>"#,
                r#"<span class="hl-s">&quot;</span>"#,
            )
        );
    }

    #[test]
    fn placeholder_without_name_is_one_span() {
        let html = rendered(r#""{} {:?}""#);

        assert!(html.contains(r#"<span class="hl-se">{}</span>"#));
        assert!(html.contains(r#"<span class="hl-se">{:?}</span>"#));
    }

    #[test]
    fn doubled_braces_are_plain_text() {
        assert_eq!(
            rendered(r#""{{x}}""#),
            r#"<span class="hl-s">&quot;{{x}}&quot;</span>"#
        );
    }
}

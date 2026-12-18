use super::common::{at, emit, escape_char, escape_into, is_ident_char, is_ident_start, quoted_end,
                    render_string, scan, slice};

pub(super) fn highlight(code: &str) -> String {
    let mut out = String::with_capacity(code.len() * 2);

    for line in code.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let is_header = trimmed.starts_with('[') && !trimmed.contains(['=', '"']);

        if is_header {
            header(&mut out, line);
        } else {
            values(&mut out, line);
        }
    }

    out
}

/// A table header such as `[dependencies]` or `[[bin]]`.
fn header(out: &mut String, line: &str) {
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
fn values(out: &mut String, line: &str) {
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

            emit(out, word_class(&chars, end, &word), &word);
            i = end;
        } else {
            escape_char(out, c);
            i += 1;
        }
    }
}

/// A word followed by `=` is a key; `true` and `false` are keywords.
fn word_class(chars: &[char], end: usize, word: &str) -> &'static str {
    let next = scan(chars, end, |c| c == ' ' || c == '\t');

    if at(chars, next) == Some('=') {
        "hl-p"
    } else if matches!(word, "true" | "false") {
        "hl-k"
    } else {
        ""
    }
}

/// Emits a `#` comment up to the end of the line, then the line break.
fn comment_to_end(out: &mut String, rest: &str) {
    let text = rest.trim_end_matches(['\r', '\n']);

    emit(out, "hl-c", text);
    escape_into(out, &rest[text.len()..]);
}

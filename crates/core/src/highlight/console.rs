//! A terminal session: commands plus their output.

use super::{
    common::{emit, escape_into},
    rust, shell,
};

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

pub(super) fn highlight(code: &str) -> String {
    let mut out = String::with_capacity(code.len() * 2);
    // Color of the diagnostic we are inside: `^^^^` markers use it.
    let mut level = "hl-err";

    for line in code.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);

        if body.trim_start().starts_with("$ ") {
            shell::command(&mut out, body);
        } else {
            output_line(&mut out, body, &mut level);
        }

        escape_into(&mut out, &line[body.len()..]);
    }

    out
}

/// One line of command output (compiler messages, cargo status, tests).
fn output_line(out: &mut String, line: &str, level: &mut &'static str) {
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

        // A numbered line is source code, the others carry the markers.
        if trimmed.starts_with(|c: char| c.is_ascii_digit()) {
            out.push_str(&rust::highlight(&trimmed[len..]));
        } else {
            under_line(out, &trimmed[len..], level);
        }
    } else if let Some((len, class)) = diff_head(trimmed) {
        emit(out, "hl-gut", &trimmed[..len]);
        emit(out, class, &trimmed[len..]);
    } else if let Some((prefix, word)) = note_head(trimmed) {
        let class = word_class(&trimmed[prefix..]).unwrap_or("hl-note");

        // `help:` at the start of a line opens its own message;
        // `= help:` belongs to the message above.
        if prefix == 0 {
            *level = class;
        }

        emit(out, "hl-gut", &trimmed[..prefix]);
        emit(out, class, &trimmed[prefix..prefix + word]);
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
/// Returns the color class and the length of that head.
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

/// `3 - old` and `3 + new` of a suggested change.
/// Returns the length of the line number and the color of the rest.
fn diff_head(line: &str) -> Option<(usize, &'static str)> {
    let after_digits = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let sign = after_digits.trim_start();

    // There must be a number, then a space, then the sign.
    if after_digits.len() == line.len() || sign.len() == after_digits.len() {
        return None;
    }

    let class = match sign.chars().next()? {
        '-' => "hl-err",
        '+' | '~' => "hl-ok",
        _ => return None,
    };

    if sign.len() > 1 && !sign[1..].starts_with(' ') {
        return None;
    }

    Some((line.len() - sign.len(), class))
}

/// The color of a text that starts with `help:` or `note:`.
fn word_class(text: &str) -> Option<&'static str> {
    if text.starts_with("help:") {
        Some("hl-help")
    } else if text.starts_with("note:") {
        Some("hl-note")
    } else {
        None
    }
}

fn is_mark(c: char) -> bool {
    matches!(c, '^' | '-' | '+' | '~')
}

/// A line under the source: `^^^^ help: …`, `---- label`, `+++` or `|___^`.
fn under_line(out: &mut String, rest: &str, level: &str) {
    let start = rest
        .find(|c: char| !matches!(c, ' ' | '|' | '_' | '/'))
        .unwrap_or(rest.len());
    let (lead, mut tail) = rest.split_at(start);

    if !tail.starts_with(is_mark) {
        if word_class(tail).is_some() {
            escape_into(out, lead);
            label(out, tail, None);
        } else {
            out.push_str(&rust::highlight(rest));
        }

        return;
    }

    // `_` and `/` are part of a marker that spans several lines.
    if lead.contains(['_', '/']) {
        emit(out, level, lead);
    } else {
        escape_into(out, lead);
    }

    let mut color = level;

    while let Some(mark) = tail.chars().next().filter(|&c| is_mark(c)) {
        color = match mark {
            '^' => level,
            '-' => "hl-info",
            _ => "hl-ok",
        };

        let run = tail.find(|c: char| c != mark).unwrap_or(tail.len());
        emit(out, color, &tail[..run]);
        tail = &tail[run..];

        let gap = tail
            .find(|c: char| !matches!(c, ' ' | '|'))
            .unwrap_or(tail.len());
        escape_into(out, &tail[..gap]);
        tail = &tail[gap..];
    }

    label(out, tail, Some(color));
}

/// The text after the markers. `help:` and `note:` have their own color,
/// any other label has the color of its marker.
fn label(out: &mut String, text: &str, marker: Option<&str>) {
    if text.is_empty() {
        return;
    }

    match word_class(text).or(marker) {
        Some(class) => emit(out, class, text),
        None => escape_into(out, text),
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

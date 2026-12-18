use super::common::{at, emit, escape_char, escape_into, is_ident_char, quoted_end, scan, slice};

/// A shell snippet. Every line is a command; a leading `$ ` is the prompt.
pub(super) fn highlight(code: &str) -> String {
    let mut out = String::with_capacity(code.len() * 2);

    for line in code.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);

        command(&mut out, body);
        escape_into(&mut out, &line[body.len()..]);
    }

    out
}

/// One command line, with an optional `$ ` prompt in front.
/// The console highlighter uses it too.
pub(super) fn command(out: &mut String, line: &str) {
    let trimmed = line.trim_start();

    match trimmed.strip_prefix("$ ") {
        Some(rest) => {
            escape_into(out, &line[..line.len() - trimmed.len()]);
            emit(out, "hl-pr", "$");
            out.push(' ');
            words(out, rest);
        }
        None => words(out, line),
    }
}

fn words(out: &mut String, line: &str) {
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

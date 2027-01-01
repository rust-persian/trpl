use crate::highlight::{self, Lang};

/// Builds `<pre><code class="language-…">…</code></pre>` with colored tokens.
/// Hidden Rust lines (`# code`) stay in the HTML, wrapped in
/// `<span class="boring">`, so the eye button can show them again.
pub fn code_html(info: &str, code: &str) -> String {
    let lang_name = info.split(' ').next().unwrap_or_default();
    let lang = Lang::from_info(lang_name);

    let (body, has_hidden) = if lang == Lang::Rust {
        highlight_rust(code)
    } else {
        (highlight::highlight(lang, code), false)
    };

    let mut html = String::from("<pre");

    // The JS adds the eye button only to blocks that have this class.
    if has_hidden {
        html.push_str(" class=\"has-hidden\"");
    }

    html.push_str("><code");

    // Same class as before (`language-rust,ignore`), so the CSS labels keep working.
    if !lang_name.is_empty() {
        html.push_str(" class=\"language-");
        highlight::escape_into(&mut html, lang_name);
        html.push('"');
    }

    html.push('>');
    html.push_str(&body);
    html.push_str("</code></pre>\n");

    html
}

/// Highlights Rust code piece by piece. Every run of hidden lines is
/// wrapped in `<span class="boring">`. Returns the HTML and whether
/// the code has any hidden line.
fn highlight_rust(code: &str) -> (String, bool) {
    let mut out = String::new();
    let mut has_hidden = false;

    for (hidden, text) in split_hidden_segments(code) {
        let colored = highlight::highlight(Lang::Rust, &text);

        if hidden {
            has_hidden = true;
            out.push_str("<span class=\"boring\">");
            out.push_str(&colored);
            out.push_str("</span>");
        } else {
            out.push_str(&colored);
        }
    }

    (out, has_hidden)
}

/// Rustdoc rules: `# code` is hidden, `## code` shows as `# code`.
/// Cuts the code into runs of lines with the same state:
/// `(is_hidden, text)`. The `# ` marker is removed from hidden lines.
pub(crate) fn split_hidden_segments(text: &str) -> Vec<(bool, String)> {
    let mut segments: Vec<(bool, String)> = Vec::new();

    for line in text.split_inclusive('\n') {
        let indent = line.len() - line.trim_start().len();
        let body = &line[indent..];

        let (hidden, shown) = if body.trim_end() == "#" {
            // A lone `#` is an empty hidden line; keep its line break.
            (true, format!("{}{}", &line[..indent], &body[1..]))
        } else if let Some(rest) = body.strip_prefix("# ") {
            (true, format!("{}{}", &line[..indent], rest))
        } else if let Some(rest) = body.strip_prefix("##") {
            // `## code` shows as `# code`.
            (false, format!("{}#{}", &line[..indent], rest))
        } else {
            (false, line.to_string())
        };

        match segments.last_mut() {
            Some((last_hidden, last_text)) if *last_hidden == hidden => {
                last_text.push_str(&shown);
            }
            _ => segments.push((hidden, shown)),
        }
    }

    segments
}

//! Small pure helpers for links, titles and Persian digits.

/// `ch04-01-foo.md` -> `/book/ch04-01-foo.html`
pub fn page_href(file_name: &str) -> String {
    format!("/book/{}", file_name.replace(".md", ".html"))
}

/// `# Title` -> `Title`
pub fn heading_text(markdown: &str) -> String {
    markdown.trim_start_matches('#').trim().to_string()
}

pub fn persian_digits(n: u64) -> String {
    n.to_string()
        .chars()
        .map(|c| match c.to_digit(10) {
            Some(d) => char::from_u32('۰' as u32 + d).unwrap_or(c),
            None => c,
        })
        .collect()
}

/// `ch04-00-foo.md`   -> (false, «۴»)
/// `ch04-01-foo.md`   -> (true,  «۴.۱»)
/// `appendix-01-x.md` -> (true,  «پ.۱»)
/// `title-page.md`    -> (false, «•»)
pub fn index_position(file_name: &str) -> (bool, String) {
    let stem = file_name.trim_end_matches(".md");
    let mut parts = stem.splitn(3, '-');
    let first = parts.next().unwrap_or_default();
    let second = parts.next().unwrap_or_default();

    if let Some(chapter_no) = first.strip_prefix("ch").and_then(|n| n.parse::<u32>().ok()) {
        let section_no = second.parse::<u32>().unwrap_or(0);

        return if chapter_no == 0 && section_no == 0 {
            (false, "•".to_string())
        } else if section_no == 0 {
            (false, persian_digits(u64::from(chapter_no)))
        } else {
            (
                true,
                format!(
                    "{}.{}",
                    persian_digits(u64::from(chapter_no)),
                    persian_digits(u64::from(section_no))
                ),
            )
        };
    }

    if first == "appendix" {
        let section_no = second.parse::<u32>().unwrap_or(0);

        return if section_no == 0 {
            (false, "پ".to_string())
        } else {
            (true, format!("پ.{}", persian_digits(u64::from(section_no))))
        };
    }

    (false, "•".to_string())
}

/// `/book/translate/{mode}?hash=…&back=…` with both values URL-encoded.
/// `mode` is `new` or `edit`.
pub fn translate_url(mode: &str, hash: &str, back: &str) -> String {
    format!(
        "/book/translate/{mode}?hash={}&back={}",
        urlencoding::encode(hash),
        urlencoding::encode(back),
    )
}

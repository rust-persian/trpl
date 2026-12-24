//! The text of the files that the publisher writes into the repository,
//! and the rules to read them back.
//!
//! A translation file has one section per block. A line like
//! `<!-- block HASH -->` starts a section, and the hash is the key of the
//! block (the same key as in the `translations` table).

use anyhow::{Result, bail};
use std::collections::HashMap;

pub type Sections = Vec<(String, String)>;
/// (path in the repository, new text of the file)
pub type Files = Vec<(String, String)>;

const MARKER_START: &str = "<!-- block ";
const MARKER_END: &str = " -->";

/// Names come from the database; the path of a file is built from them.
/// Only plain characters are allowed, so a strange name can never point
/// outside `content/`.
pub fn safe_name(name: &str) -> Result<()> {
    let plain = name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'));

    if name.is_empty() || name.contains("..") || name.starts_with('/') || !plain {
        bail!("unsafe file name: {name}");
    }

    Ok(())
}

pub fn translation_path(file_name: &str) -> Result<String> {
    safe_name(file_name)?;

    Ok(format!("content/translations/{file_name}"))
}

pub fn project_path(slug: &str) -> Result<String> {
    safe_name(slug)?;

    Ok(format!("content/projects/{slug}.md"))
}

/// A body that contains a marker line would break the file.
pub fn check_body(body: &str) -> Result<()> {
    if body.contains(MARKER_START) {
        bail!("the text contains a block marker");
    }

    Ok(())
}

fn marker_hash(line: &str) -> Option<&str> {
    line.strip_prefix(MARKER_START)?.strip_suffix(MARKER_END)
}

/// Reads a translation file. Lines before the first marker (the header)
/// are ignored.
pub fn parse_translation_file(text: &str) -> Sections {
    let mut sections: Sections = Vec::new();

    for line in text.lines() {
        if let Some(hash) = marker_hash(line) {
            sections.push((hash.to_string(), String::new()));
        } else if let Some((_, body)) = sections.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }

    for (_, body) in &mut sections {
        *body = body.trim().to_string();
    }

    sections
}

pub fn render_translation_file(file_name: &str, sections: &[(String, String)]) -> String {
    let mut out = format!(
        "<!-- Persian translation of {file_name}. Every block is marked with the hash \
         of its English source. Written by the publisher; do not edit by hand. -->\n"
    );

    for (hash, body) in sections {
        out.push('\n');
        out.push_str(MARKER_START);
        out.push_str(hash);
        out.push_str(MARKER_END);
        out.push('\n');
        out.push_str(&body.replace("\r\n", "\n"));
        out.push('\n');
    }

    out
}

/// Puts the text of one block into the file: replaces it when the block is
/// already there, else inserts it where the book has it (`order` is the
/// list of block hashes of the chapter, in book order).
pub fn upsert_section(sections: &mut Sections, order: &[String], hash: &str, body: &str) {
    if let Some(entry) = sections.iter_mut().find(|(h, _)| h == hash) {
        entry.1 = body.to_string();
        return;
    }

    let mut rank: HashMap<&str, usize> = HashMap::new();
    for (index, h) in order.iter().enumerate() {
        rank.entry(h.as_str()).or_insert(index);
    }

    let rank_of = |h: &str| rank.get(h).copied().unwrap_or(usize::MAX);
    let mine = rank_of(hash);

    let at = sections
        .iter()
        .position(|(h, _)| rank_of(h) > mine)
        .unwrap_or(sections.len());

    sections.insert(at, (hash.to_string(), body.to_string()));
}

pub struct ProjectDoc<'a> {
    pub slug: &'a str,
    pub title: &'a str,
    pub summary: &'a str,
    pub difficulty: &'a str,
    pub prerequisites: &'a str,
    pub crates: &'a str,
    pub body: &'a str,
}

/// A JSON string is also a valid YAML string, so quotes, colons and
/// Persian text need no special care.
fn quote(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string())
}

fn yaml_list(key: &str, text: &str) -> String {
    let items: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    if items.is_empty() {
        return format!("{key}: []\n");
    }

    let mut out = format!("{key}:\n");

    for item in items {
        out.push_str("  - ");
        out.push_str(&quote(item));
        out.push('\n');
    }

    out
}

pub fn render_project(doc: &ProjectDoc) -> String {
    format!(
        "---\ntitle: {}\nslug: {}\ndifficulty: {}\nsummary: {}\n{}{}---\n\n{}\n",
        quote(doc.title),
        quote(doc.slug),
        quote(doc.difficulty),
        quote(doc.summary),
        yaml_list("prerequisites", doc.prerequisites),
        yaml_list("crates", doc.crates),
        doc.body.replace("\r\n", "\n").trim_end(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order() -> Vec<String> {
        ["a", "b", "c", "d"].map(String::from).to_vec()
    }

    fn hashes(sections: &Sections) -> Vec<&str> {
        sections.iter().map(|(h, _)| h.as_str()).collect()
    }

    #[test]
    fn a_file_reads_back_the_same() {
        let sections: Sections = vec![
            ("a".to_string(), "سلام\n\nدنیا".to_string()),
            ("b".to_string(), "x".to_string()),
        ];

        let text = render_translation_file("ch01.md", &sections);

        assert_eq!(parse_translation_file(&text), sections);
    }

    #[test]
    fn a_new_block_goes_where_the_book_has_it() {
        let mut sections: Sections = vec![
            ("a".to_string(), "1".to_string()),
            ("c".to_string(), "3".to_string()),
        ];

        upsert_section(&mut sections, &order(), "b", "2");
        upsert_section(&mut sections, &order(), "d", "4");

        assert_eq!(hashes(&sections), ["a", "b", "c", "d"]);
    }

    #[test]
    fn an_existing_block_is_replaced_not_repeated() {
        let mut sections: Sections = vec![("a".to_string(), "old".to_string())];

        upsert_section(&mut sections, &order(), "a", "new");

        assert_eq!(sections, vec![("a".to_string(), "new".to_string())]);
    }

    #[test]
    fn strange_names_are_refused() {
        assert!(safe_name("ch01-01.md").is_ok());
        assert!(safe_name("../secret").is_err());
        assert!(safe_name("/etc/passwd").is_err());
        assert!(safe_name("a b").is_err());
    }

    #[test]
    fn a_project_file_has_quoted_metadata() {
        let text = render_project(&ProjectDoc {
            slug: "bubble-sort",
            title: "مرتب‌سازی حبابی: شروع",
            summary: "x",
            difficulty: "easy",
            prerequisites: "ch03-01.md\nch03-02.md\n",
            crates: "",
            body: "متن\n\n",
        });

        assert!(text.starts_with("---\ntitle: \"مرتب‌سازی حبابی: شروع\"\n"));
        assert!(text.contains("prerequisites:\n  - \"ch03-01.md\"\n  - \"ch03-02.md\"\n"));
        assert!(text.contains("crates: []\n"));
        assert!(text.ends_with("---\n\nمتن\n"));
    }
}

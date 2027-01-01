//! Building the prompt files of one chapter.

/// How many characters of the block hash are written in a marker.
pub const ID_LEN: usize = 12;

/// One block that still needs a translation.
pub struct Pending {
    pub hash: String,
    pub source: String,
    /// The Persian text right before this block, if the book has one.
    pub previous: Option<String>,
}

/// The short id of a block, used in `[[BLOCK id]]`.
pub fn short_id(hash: &str) -> &str {
    hash.get(..ID_LEN).unwrap_or(hash)
}

/// Groups blocks so that every group has about `max_chars` characters of
/// English. A block is never cut; a very long one gets its own group.
pub fn batches(blocks: &[Pending], max_chars: usize) -> Vec<&[Pending]> {
    let mut result = Vec::new();
    let mut start = 0;
    let mut size = 0;

    for (index, block) in blocks.iter().enumerate() {
        let length = block.source.chars().count();

        if index > start && size + length > max_chars {
            result.push(&blocks[start..index]);
            start = index;
            size = 0;
        }

        size += length;
    }

    if start < blocks.len() {
        result.push(&blocks[start..]);
    }

    result
}

/// The English terms of the glossary: lines such as `- heap = هیپ`.
pub fn glossary_terms(glossary: &str) -> Vec<String> {
    glossary
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- "))
        .filter_map(|line| line.split_once('='))
        .map(|(english, _)| english.trim().to_string())
        .filter(|english| !english.is_empty())
        .collect()
}

/// `true` when `text` has `term` as a whole word (a plural `s` is allowed).
fn has_word(text: &str, term: &str) -> bool {
    let text = text.to_lowercase();
    let term = term.to_lowercase();
    let is_letter = |c: char| c.is_ascii_alphanumeric();

    text.match_indices(&term).any(|(start, found)| {
        let before = text[..start].chars().next_back();
        let mut after = text[start + found.len()..].chars();
        let mut next = after.next();

        if next == Some('s') {
            next = after.next();
        }

        !before.is_some_and(is_letter) && !next.is_some_and(is_letter)
    })
}

/// The terms that appear for the first time in the chapter inside `batch`.
/// `chapter` is the English text of every translatable block, in order.
pub fn first_terms(
    terms: &[String],
    chapter: &[(String, String)],
    batch: &[Pending],
) -> Vec<String> {
    terms
        .iter()
        .filter(|term| {
            chapter
                .iter()
                .find(|(_, source)| has_word(source, term))
                .is_some_and(|(hash, _)| batch.iter().any(|b| &b.hash == hash))
        })
        .cloned()
        .collect()
}

/// Fills the template (`prompts/translate.md`) for one batch.
pub fn fill(template: &str, glossary: &str, first: &[String], batch: &[Pending]) -> String {
    let context = batch
        .first()
        .and_then(|block| block.previous.as_deref())
        .unwrap_or("(این ابتدای فصل است)");

    let first = if first.is_empty() {
        "(هیچ‌کدام)".to_string()
    } else {
        first.join(", ")
    };

    let blocks: String = batch
        .iter()
        .map(|b| format!("[[BLOCK {}]]\n{}\n\n", short_id(&b.hash), b.source))
        .collect();

    // The blocks go in last, so nothing inside the book is replaced.
    template
        .replace("{{GLOSSARY}}", glossary.trim())
        .replace("{{FIRST_TERMS}}", &first)
        .replace("{{CONTEXT}}", context)
        .replace("{{BLOCKS}}", blocks.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(hash: &str, source: &str) -> Pending {
        Pending {
            hash: hash.to_string(),
            source: source.to_string(),
            previous: None,
        }
    }

    #[test]
    fn long_text_is_split_without_cutting_a_block() {
        let blocks = [block("a", "12345"), block("b", "12345"), block("c", "1")];
        let sizes: Vec<usize> = batches(&blocks, 6).iter().map(|b| b.len()).collect();

        assert_eq!(sizes, [1, 2]);
    }

    #[test]
    fn a_term_is_first_only_once() {
        let chapter = [
            ("a".to_string(), "Variables are nice".to_string()),
            ("b".to_string(), "a variable".to_string()),
        ];
        let terms = ["variable".to_string()];

        assert_eq!(first_terms(&terms, &chapter, &[block("a", "")]), terms);
        assert!(first_terms(&terms, &chapter, &[block("b", "")]).is_empty());
    }
}

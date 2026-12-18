use std::collections::HashSet;

/// Returns how similar two texts are, from `0.0` (nothing in common)
/// to `1.0` (same words). It compares the sets of lowercase words.
pub fn similarity(a: &str, b: &str) -> f64 {
    let words = |text: &str| -> HashSet<String> {
        text.split_whitespace().map(str::to_lowercase).collect()
    };

    let words_a = words(a);
    let words_b = words(b);

    let union = words_a.union(&words_b).count();
    if union == 0 {
        return 0.0;
    }

    let common = words_a.intersection(&words_b).count();

    common as f64 / union as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_text_is_fully_similar() {
        assert!((similarity("a b c", "a b c") - 1.0).abs() < 1e-9);
    }

    #[test]
    fn one_changed_word_gives_partial_score() {
        // 3 common words out of 5 different words in total: 3 / 5
        let score = similarity("the quick brown fox", "the quick red fox");
        assert!((score - 0.6).abs() < 1e-9);
    }

    #[test]
    fn empty_texts_have_no_similarity() {
        assert!(similarity("", "").abs() < 1e-9);
    }
}

//! Reading the answer of the AI model.

/// The blocks of one answer file.
#[derive(Debug, Default)]
pub struct Answer {
    /// `(short id, Persian text)`
    pub blocks: Vec<(String, String)>,
    /// `false` means `[[END]]` is missing: the answer was cut off.
    pub complete: bool,
}

/// Reads `[[BLOCK id]]` sections up to `[[END]]`. Text before the first marker
/// and after `[[END]]` is ignored. Without `[[END]]` the last block is dropped,
/// because it may be half written.
pub fn parse(text: &str) -> Answer {
    let mut answer = Answer::default();
    let mut current: Option<(String, Vec<&str>)> = None;

    let finish = |(id, lines): (String, Vec<&str>)| (id, lines.join("\n").trim().to_string());

    for line in text.lines() {
        let marker = line.trim();

        if marker == "[[END]]" {
            if let Some(section) = current.take() {
                answer.blocks.push(finish(section));
            }
            answer.complete = true;
            break;
        }

        if let Some(id) = marker
            .strip_prefix("[[BLOCK ")
            .and_then(|rest| rest.strip_suffix("]]"))
        {
            if let Some(section) = current.take() {
                answer.blocks.push(finish(section));
            }
            current = Some((id.trim().to_string(), Vec::new()));
        } else if let Some((_, lines)) = current.as_mut() {
            lines.push(line);
        }
    }

    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_read_until_end() {
        let answer = parse("سلام\n[[BLOCK ab]]\nیک\n\nدو\n[[BLOCK cd]]\nسه\n[[END]]\nاصطلاحات");

        assert!(answer.complete);
        assert_eq!(answer.blocks[0], ("ab".into(), "یک\n\nدو".into()));
        assert_eq!(answer.blocks[1], ("cd".into(), "سه".into()));
    }

    #[test]
    fn a_cut_answer_loses_its_last_block() {
        let answer = parse("[[BLOCK ab]]\nیک\n[[BLOCK cd]]\nنیمه");

        assert!(!answer.complete);
        assert_eq!(answer.blocks.len(), 1);
    }
}

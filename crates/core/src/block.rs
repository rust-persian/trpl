use pulldown_cmark::{Event, Options, Parser, Tag};
use sha2::{Digest, Sha256};
use std::ops::Range;

#[derive(Debug, Clone, Copy)]
pub enum BlockKind {
    Heading,
    Paragraph,
    Code,
    Quote,
    Html,
    List,
    Table,
    Other,
}

impl BlockKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Heading => "heading",
            Self::Paragraph => "paragraph",
            Self::Code => "code",
            Self::Quote => "quote",
            Self::Html => "html",
            Self::List => "list",
            Self::Table => "table",
            Self::Other => "other",
        }
    }

    /// The opposite of `as_str`. Unknown names become `Other`.
    pub fn from_name(name: &str) -> Self {
        match name {
            "heading" => Self::Heading,
            "paragraph" => Self::Paragraph,
            "code" => Self::Code,
            "quote" => Self::Quote,
            "html" => Self::Html,
            "list" => Self::List,
            "table" => Self::Table,
            _ => Self::Other,
        }
    }

    /// Only these kinds of block can have a Persian translation.
    pub fn is_translatable(&self) -> bool {
        matches!(
            self,
            Self::Heading | Self::Paragraph | Self::Quote | Self::List | Self::Table
        )
    }
}

pub struct Block {
    position: usize,
    kind: BlockKind,
    source: String,
    hash: String,
}

impl Block {
    pub fn new(position: usize, kind: BlockKind, source: &str, hash: &str) -> Self {
        Self {
            position,
            kind,
            source: source.to_string(),
            hash: hash.to_string(),
        }
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn kind(&self) -> &BlockKind {
        &self.kind
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn hash(&self) -> &str {
        &self.hash
    }
}

/// Splits Markdown into its top-level blocks.
pub fn split_blocks(markdown: &str) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut depth: usize = 0;
    let mut start_range: Option<Range<usize>> = None;
    let mut current_kind = BlockKind::Other;
    let mut paragraph_has_text = false;

    let parser = Parser::new_ext(markdown, Options::ENABLE_TABLES);
    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    start_range = Some(range);
                    current_kind = match tag {
                        Tag::Paragraph => BlockKind::Paragraph,
                        Tag::Heading { .. } => BlockKind::Heading,
                        Tag::CodeBlock(_) => BlockKind::Code,
                        Tag::BlockQuote(_) => BlockKind::Quote,
                        Tag::List(_) => BlockKind::List,
                        Tag::Table(_) => BlockKind::Table,
                        Tag::HtmlBlock => BlockKind::Html,
                        _ => BlockKind::Other,
                    };
                    paragraph_has_text = false;
                }
                depth += 1;
            }
            Event::Text(t)
            if matches!(current_kind, BlockKind::Paragraph) && !t.trim().is_empty() =>
                {
                    paragraph_has_text = true;
                }
            Event::Code(_) if matches!(current_kind, BlockKind::Paragraph) => {
                paragraph_has_text = true;
            }
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                if depth == 0
                    && let Some(s) = start_range.take()
                {
                    let source = &markdown[s];
                    let kind =
                        if matches!(current_kind, BlockKind::Paragraph) && !paragraph_has_text {
                            BlockKind::Html
                        } else {
                            current_kind
                        };
                    push_block(&mut blocks, kind, source);
                }
            }
            Event::Rule if depth == 0 => {
                let source = &markdown[range];

                push_block(&mut blocks, BlockKind::Other, source);
            }
            _ => {}
        }
    }

    blocks
}

/// Returns the hex SHA-256 of a block. Whitespace differences
/// are ignored for everything except code.
pub fn hash_source(kind: &BlockKind, source: &str) -> String {
    let normalized: String = match kind {
        BlockKind::Code => source.to_string(),
        _ => {
            let trimmed = source
                .lines()
                .map(|line| line.trim_start().trim_start_matches('>'))
                .collect::<Vec<&str>>()
                .join("\n");

            trimmed.split_whitespace().collect::<Vec<_>>().join(" ")
        }
    };

    let digest = Sha256::digest(normalized.as_bytes());

    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn push_block(blocks: &mut Vec<Block>, kind: BlockKind, source: &str) {
    let source = source.trim_end();
    let hash = hash_source(&kind, source);

    blocks.push(Block::new(blocks.len(), kind, source, &hash));
}

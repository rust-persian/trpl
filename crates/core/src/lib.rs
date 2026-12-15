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
                    }
                }
                depth += 1;
            }
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                if depth == 0
                    && let Some(s) = start_range.take()
                {
                    let source = &markdown[s];
                    push_block(&mut blocks, current_kind, source);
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

/// Returns the reference link definitions of a chapter, in source order.
pub fn link_definitions(markdown: &str) -> String {
    let parser = Parser::new(markdown);

    let mut spans: Vec<_> = parser
        .reference_definitions()
        .iter()
        .map(|(_, def)| def.span.clone())
        .collect();

    spans.sort_by_key(|span| span.start);

    spans
        .into_iter()
        .map(|s| markdown[s].trim_end())
        .collect::<Vec<_>>()
        .join("\n")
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

//! The core logic of the project: splitting Markdown into blocks,
//! hashing them, rendering them to HTML and comparing two texts.

mod block;
mod code;
mod highlight;
mod render;
mod similar;

pub use block::{Block, BlockKind, hash_source, split_blocks};
pub use render::{link_definitions, render_html, render_html_with_ids};
pub use similar::similarity;

pub const UPSTREAM_REPO: &str = "https://github.com/rust-lang/book";
pub const LICENSE_MIT_URL: &str = "https://github.com/rust-lang/book/blob/main/LICENSE-MIT";
pub const LICENSE_APACHE_URL: &str = "https://github.com/rust-lang/book/blob/main/LICENSE-APACHE";

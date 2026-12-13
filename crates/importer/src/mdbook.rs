use anyhow::{Context, Result};
use std::path::Path;

pub struct Chapter {
    file_name: String,
    position: usize,
    markdown: String,
}

impl Chapter {
    pub fn new(file_name: &str, position: usize, markdown: &str) -> Self {
        Self {
            file_name: file_name.to_string(),
            position,
            markdown: markdown.to_string(),
        }
    }

    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn markdown(&self) -> &str {
        &self.markdown
    }
}

/// Builds the book at `book_dir` into Markdown files in `out_dir`.
pub fn build(book_dir: &Path, out_dir: &Path) -> Result<()> {
    let absolute_out = std::path::absolute(out_dir)
        .with_context(|| format!("failed to fetch absolute output directory at {out_dir:?}"))?;

    let out = std::process::Command::new("mdbook")
        .env("MDBOOK_OUTPUT", "{\"markdown\":{}}")
        .env("MDBOOK_PREPROCESSOR__TRPL_LISTING__OUTPUT_MODE", "simple")
        .arg("build")
        .arg(book_dir)
        .arg("-d")
        .arg(absolute_out)
        .output()
        .with_context(|| "failed to execute `mdbook build`")?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);

        anyhow::bail!("`mdbook build` failed ({}): {}", out.status, stderr.trim());
    }

    Ok(())
}

/// Returns chapter file names from SUMMARY.md, in book order.
fn parse_summary(summary: &str) -> Vec<String> {
    let mut chapters: Vec<String> = Vec::new();

    for line in summary.lines() {
        if let Some(tup1) = line.split_once("](")
            && let Some(tup2) = tup1.1.split_once(')')
        {
            let first = tup2.0;
            if first.ends_with(".md") {
                chapters.push(first.to_string());
            }
        }
    }

    chapters
}

/// Reads the built chapters in the order given by `src/SUMMARY.md`.
pub fn read_chapters(book_dir: &Path, out_dir: &Path) -> Result<Vec<Chapter>> {
    let mut chapters: Vec<Chapter> = Vec::new();

    let contents = std::fs::read_to_string(book_dir.join("src/SUMMARY.md"))
        .with_context(|| "failed to read `src/SUMMARY.md`")?;

    let file_names = parse_summary(&contents);

    for (position, name) in file_names.iter().enumerate() {
        let ch_markdown = std::fs::read_to_string(out_dir.join(name))
            .with_context(|| format!("failed to read file `{name}`"))?;

        let new_chapter = Chapter::new(name, position, &ch_markdown);

        chapters.push(new_chapter);
    }

    Ok(chapters)
}

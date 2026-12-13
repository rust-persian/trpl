fn main() -> anyhow::Result<()> {
    let sha = importer::upstream::sync(
        "git@github.com:rust-lang/book.git",
        "main",
        std::path::Path::new("upstream/book"),
    )?;
    println!("upstream commit: {sha}");

    let book = std::path::Path::new("upstream/book");
    let out = std::path::Path::new("upstream/build");

    importer::mdbook::build(book, out)?;
    let chapters = importer::mdbook::read_chapters(book, out)?;
    println!("chapters: {}", chapters.len());

    Ok(())
}

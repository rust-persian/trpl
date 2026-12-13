fn main() -> anyhow::Result<()> {
    let sha = importer::upstream::sync(
        "git@github.com:rust-lang/book.git",
        "main",
        std::path::Path::new("upstream/book"),
    )?;
    println!("upstream commit: {sha}");

    Ok(())
}

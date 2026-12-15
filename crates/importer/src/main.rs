use anyhow::{Context, Result};
use importer::{mdbook, store, upstream};
use sea_orm::Database;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let db_url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let db = Database::connect(db_url).await?;

    let book = Path::new("upstream/book");
    let out = Path::new("upstream/build");

    let sha = upstream::sync("https://github.com/rust-lang/book", "main", book)?;

    if store::version_exists(&db, &sha).await? {
        println!("{sha} is already imported");
        return Ok(());
    }

    mdbook::build(book, out)?;
    let chapters = mdbook::read_chapters(book, out)?;
    store::save_version(&db, &sha, &chapters).await?;
    println!("imported {} chapters at {sha}", chapters.len());

    Ok(())
}

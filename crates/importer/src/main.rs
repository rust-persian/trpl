use anyhow::{Context, Result};
use book_core::UPSTREAM_REPO;
use importer::{mdbook, store, upstream};
use sea_orm::{Database, prelude::DateTimeWithTimeZone};
use std::path::Path;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let db_url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let db = Database::connect(db_url).await?;

    let book = Path::new("upstream/book");
    let out = Path::new("upstream/build");

    let sha = upstream::sync(UPSTREAM_REPO, "main", book)?;

    let date_text = upstream::head_commit_date(book)?;
    let committed_at = DateTimeWithTimeZone::parse_from_rfc3339(&date_text)
        .with_context(|| format!("failed to parse commit date `{date_text}`"))?;

    if store::version_exists(&db, &sha).await? {
        store::set_commit_date(&db, &sha, committed_at).await?;
        println!("{sha} is already imported");
        return Ok(());
    }

    mdbook::build(book, out)?;
    let chapters = mdbook::read_chapters(book, out)?;
    store::save_version(&db, &sha, committed_at, &chapters).await?;
    println!("imported {} chapters at {sha}", chapters.len());

    Ok(())
}

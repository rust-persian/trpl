//! Command line:
//!   translator status
//!   translator export <chapter> [--size 5000]
//!   translator import <chapter> [--apply]

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use book_core::BlockKind;
use entity::{blocks, chapters, translations, versions};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Database, DatabaseConnection, EntityTrait, QueryFilter,
    QueryOrder, Set,
};
use translator::{answer, check, prompt};

const USAGE: &str = "usage:
  translator status
  translator export <chapter, e.g. ch03-02-data-types> [--size 5000]
  translator import <chapter> [--apply]";

const TEMPLATE_PATH: &str = "prompts/translate.md";
const GLOSSARY_PATH: &str = "docs/glossary.md";
/// Inside `upstream/`, which Git ignores.
const WORK_DIR: &str = "upstream/translate";
const DEFAULT_SIZE: usize = 5_000;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let db_url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let db = Database::connect(db_url).await?;

    match args.as_slice() {
        ["status"] => status(&db).await,
        ["export", name] => export(&db, name, DEFAULT_SIZE).await,
        ["export", name, "--size", size] => {
            let size = size.parse().context("--size must be a number")?;
            export(&db, name, size).await
        }
        ["import", name] => import(&db, name, false).await,
        ["import", name, "--apply"] => import(&db, name, true).await,
        _ => bail!(USAGE),
    }
}

/// `ch03-02-data-types`, with or without `.md`. Only safe characters,
/// because the name becomes a folder name.
fn chapter_stem(name: &str) -> Result<&str> {
    let stem = name.strip_suffix(".md").unwrap_or(name);

    if stem.is_empty() || !stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        bail!("bad chapter name: {name}");
    }

    Ok(stem)
}

async fn latest_chapters(db: &DatabaseConnection) -> Result<Vec<chapters::Model>> {
    let version = versions::Entity::find()
        .order_by_desc(versions::Column::Id)
        .one(db)
        .await?
        .context("no book version yet: run `just import` first")?;

    Ok(chapters::Entity::find()
        .filter(chapters::Column::VersionId.eq(version.id))
        .order_by_asc(chapters::Column::Position)
        .all(db)
        .await?)
}

/// The translatable blocks of a chapter, in order.
async fn translatable_blocks(
    db: &DatabaseConnection,
    chapter_id: i32,
) -> Result<Vec<blocks::Model>> {
    let rows = blocks::Entity::find()
        .filter(blocks::Column::ChapterId.eq(chapter_id))
        .order_by_asc(blocks::Column::Position)
        .all(db)
        .await?;

    Ok(rows
        .into_iter()
        .filter(|b| BlockKind::from_name(&b.kind).is_translatable())
        .collect())
}

/// `hash -> Persian text` of the blocks that already have one.
async fn existing(
    db: &DatabaseConnection,
    blocks: &[blocks::Model],
) -> Result<HashMap<String, String>> {
    let hashes: Vec<String> = blocks.iter().map(|b| b.hash.clone()).collect();

    let rows = translations::Entity::find()
        .filter(translations::Column::Hash.is_in(hashes))
        .all(db)
        .await?;

    Ok(rows.into_iter().map(|r| (r.hash, r.body)).collect())
}

async fn status(db: &DatabaseConnection) -> Result<()> {
    for chapter in latest_chapters(db).await? {
        let blocks = translatable_blocks(db, chapter.id).await?;
        let done = existing(db, &blocks).await?;
        let left = blocks
            .iter()
            .filter(|b| !done.contains_key(&b.hash))
            .count();

        if left > 0 {
            println!("{left:>4} left  {}", chapter.file_name);
        }
    }

    Ok(())
}

async fn find_chapter(db: &DatabaseConnection, stem: &str) -> Result<chapters::Model> {
    let file_name = format!("{stem}.md");

    latest_chapters(db)
        .await?
        .into_iter()
        .find(|c| c.file_name == file_name)
        .with_context(|| format!("no chapter named {file_name}"))
}

async fn export(db: &DatabaseConnection, name: &str, size: usize) -> Result<()> {
    let stem = chapter_stem(name)?;
    let template =
        fs::read_to_string(TEMPLATE_PATH).with_context(|| format!("read {TEMPLATE_PATH}"))?;
    let glossary =
        fs::read_to_string(GLOSSARY_PATH).with_context(|| format!("read {GLOSSARY_PATH}"))?;

    let chapter = find_chapter(db, stem).await?;
    let blocks = translatable_blocks(db, chapter.id).await?;
    let done = existing(db, &blocks).await?;

    let mut seen = HashSet::new();
    let mut pending = Vec::new();
    let mut previous: Option<String> = None;

    for block in &blocks {
        if let Some(body) = done.get(&block.hash) {
            previous = Some(body.clone());
        } else {
            // The same text twice in a chapter is translated once.
            if seen.insert(block.hash.clone()) {
                pending.push(prompt::Pending {
                    hash: block.hash.clone(),
                    source: block.source.clone(),
                    previous: previous.clone(),
                });
            }
            previous = None;
        }
    }

    let dir = Path::new(WORK_DIR).join(stem);
    fs::create_dir_all(&dir)?;
    remove_old_prompts(&dir)?;

    if pending.is_empty() {
        println!("nothing left to translate in {stem}");
        return Ok(());
    }

    let chapter_text: Vec<(String, String)> = blocks
        .iter()
        .map(|b| (b.hash.clone(), b.source.clone()))
        .collect();
    let terms = prompt::glossary_terms(&glossary);
    let batches = prompt::batches(&pending, size);

    for (index, batch) in batches.iter().enumerate() {
        let first = prompt::first_terms(&terms, &chapter_text, batch);
        let text = prompt::fill(&template, &glossary, &first, batch);
        let number = index + 1;

        fs::write(dir.join(format!("{number:02}.prompt.md")), text)?;

        // Never overwrite an answer that was already pasted.
        let answer_path = dir.join(format!("{number:02}.fa.md"));
        if !answer_path.exists() {
            fs::write(answer_path, "")?;
        }
    }

    println!(
        "{} blocks in {} prompt files: {}",
        pending.len(),
        batches.len(),
        dir.display()
    );

    Ok(())
}

fn remove_old_prompts(dir: &Path) -> Result<()> {
    for path in files_ending(dir, ".prompt.md")? {
        fs::remove_file(path)?;
    }

    Ok(())
}

fn files_ending(dir: &Path, suffix: &str) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();

    for entry in fs::read_dir(dir).with_context(|| format!("read {}", dir.display()))? {
        let path = entry?.path();
        if path.to_string_lossy().ends_with(suffix) {
            paths.push(path);
        }
    }

    paths.sort();
    Ok(paths)
}

async fn import(db: &DatabaseConnection, name: &str, apply: bool) -> Result<()> {
    let stem = chapter_stem(name)?;
    let chapter = find_chapter(db, stem).await?;
    let blocks = translatable_blocks(db, chapter.id).await?;
    let mut done: HashSet<String> = existing(db, &blocks).await?.into_keys().collect();

    let by_id: HashMap<&str, &blocks::Model> = blocks
        .iter()
        .map(|b| (prompt::short_id(&b.hash), b))
        .collect();

    let dir = Path::new(WORK_DIR).join(stem);
    let (mut good, mut bad) = (0_usize, 0_usize);

    for path in files_ending(&dir, ".fa.md")? {
        let text = fs::read_to_string(&path)?;
        if text.trim().is_empty() {
            continue;
        }

        let answer = answer::parse(&text);
        if !answer.complete {
            println!("{}: [[END]] نیست؛ جواب ناقص است", path.display());
        }

        for (id, body) in answer.blocks {
            let Some(block) = by_id.get(id.as_str()) else {
                println!("{}: [{id}] چنین بلوکی در فصل نیست", path.display());
                bad += 1;
                continue;
            };

            // An existing translation is never replaced from here.
            if done.contains(&block.hash) {
                continue;
            }

            let kind = BlockKind::from_name(&block.kind);
            let problems = check::problems(&kind, &block.source, &body, &chapter.link_definitions);

            if !problems.is_empty() {
                println!("{}: [{id}] {}", path.display(), problems.join(" | "));
                bad += 1;
                continue;
            }

            if apply {
                translations::ActiveModel {
                    hash: Set(block.hash.clone()),
                    body: Set(body),
                    status: Set("draft".to_string()),
                    ..Default::default()
                }
                .insert(db)
                .await?;
            }

            done.insert(block.hash.clone());
            good += 1;
        }
    }

    let left = blocks.iter().filter(|b| !done.contains(&b.hash)).count();
    let verb = if apply {
        "saved as drafts"
    } else {
        "ready (dry run, add --apply)"
    };
    println!("{good} {verb}, {bad} refused, {left} still without translation");

    Ok(())
}

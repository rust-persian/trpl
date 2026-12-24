use anyhow::Result;
use entity::{blocks, chapters, translations, versions};
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, QueryTrait,
};
use std::collections::{HashMap, HashSet};

/// The block kinds that can have a translation.
const TRANSLATABLE: [&str; 5] = ["heading", "paragraph", "quote", "list", "table"];

pub async fn latest_version(db: &DatabaseConnection) -> Result<Option<versions::Model>> {
    let version = versions::Entity::find().order_by_id_desc().one(db).await?;

    Ok(version)
}

pub async fn chapters_of(db: &DatabaseConnection, version_id: i32) -> Result<Vec<chapters::Model>> {
    let chapters = chapters::Entity::find()
        .filter(chapters::Column::VersionId.eq(version_id))
        .order_by_asc(chapters::Column::Position)
        .all(db)
        .await?;

    Ok(chapters)
}

pub async fn blocks_of(db: &DatabaseConnection, chapter_id: i32) -> Result<Vec<blocks::Model>> {
    let blocks = blocks::Entity::find()
        .filter(blocks::Column::ChapterId.eq(chapter_id))
        .order_by_asc(blocks::Column::Position)
        .all(db)
        .await?;

    Ok(blocks)
}

/// Returns the first heading block of every chapter, by chapter id.
pub async fn first_headings(
    db: &DatabaseConnection,
    chapter_ids: Vec<i32>,
) -> Result<HashMap<i32, blocks::Model>> {
    let headings = blocks::Entity::find()
        .filter(blocks::Column::ChapterId.is_in(chapter_ids))
        .filter(blocks::Column::Kind.eq("heading"))
        .order_by_asc(blocks::Column::ChapterId)
        .order_by_asc(blocks::Column::Position)
        .all(db)
        .await?;

    let mut first = HashMap::new();

    for heading in headings {
        first.entry(heading.chapter_id).or_insert(heading);
    }

    Ok(first)
}

/// Finds a block by hash, but only inside the latest version.
pub async fn block_by_hash(db: &DatabaseConnection, hash: &str) -> Result<Option<blocks::Model>> {
    let Some(version) = latest_version(db).await? else {
        return Ok(None);
    };

    let block = blocks::Entity::find()
        .inner_join(chapters::Entity)
        .filter(chapters::Column::VersionId.eq(version.id))
        .filter(blocks::Column::Hash.eq(hash))
        .one(db)
        .await?;

    Ok(block)
}

/// Returns `(translated, total)` for the translatable blocks of a version.
pub async fn progress(db: &DatabaseConnection, version_id: i32) -> Result<(u64, u64)> {
    let base = blocks::Entity::find()
        .inner_join(chapters::Entity)
        .filter(chapters::Column::VersionId.eq(version_id))
        .filter(blocks::Column::Kind.is_in(TRANSLATABLE));

    let total = base.clone().count(db).await?;

    let translated_hashes = translations::Entity::find()
        .select_only()
        .column(translations::Column::Hash)
        .into_query();

    let done = base
        .filter(blocks::Column::Hash.in_subquery(translated_hashes))
        .count(db)
        .await?;

    Ok((done, total))
}

/// `chapter id -> (translated, total)` for a whole version, in two queries.
pub async fn translation_counts(
    db: &DatabaseConnection,
    version_id: i32,
) -> Result<HashMap<i32, (u64, u64)>> {
    let rows: Vec<(i32, String)> = blocks::Entity::find()
        .select_only()
        .column(blocks::Column::ChapterId)
        .column(blocks::Column::Hash)
        .inner_join(chapters::Entity)
        .filter(chapters::Column::VersionId.eq(version_id))
        .filter(blocks::Column::Kind.is_in(TRANSLATABLE))
        .into_tuple()
        .all(db)
        .await?;

    let translated: HashSet<String> = translations::Entity::find()
        .select_only()
        .column(translations::Column::Hash)
        .into_tuple::<String>()
        .all(db)
        .await?
        .into_iter()
        .collect();

    let mut counts: HashMap<i32, (u64, u64)> = HashMap::new();

    for (chapter_id, hash) in rows {
        let (done, total) = counts.entry(chapter_id).or_default();
        *total += 1;

        if translated.contains(&hash) {
            *done += 1;
        }
    }

    Ok(counts)
}

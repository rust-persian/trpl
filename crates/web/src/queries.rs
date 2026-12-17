use anyhow::Result;
use entity::{blocks, chapters, translations, versions};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    QueryOrder, QuerySelect, QueryTrait, Set,
};
use std::collections::HashMap;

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

/// Returns `hash -> Persian body` for every hash that has a translation.
pub async fn translations_for(
    db: &DatabaseConnection,
    hashes: Vec<String>,
) -> Result<HashMap<String, String>> {
    let rows = translations::Entity::find()
        .filter(translations::Column::Hash.is_in(hashes))
        .all(db)
        .await?;

    Ok(rows.into_iter().map(|row| (row.hash, row.body)).collect())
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

pub async fn translation_by_hash(
    db: &DatabaseConnection,
    hash: &str,
) -> Result<Option<translations::Model>> {
    let row = translations::Entity::find()
        .filter(translations::Column::Hash.eq(hash))
        .one(db)
        .await?;
    Ok(row)
}

pub async fn insert_translation(
    db: &DatabaseConnection,
    hash: String,
    body: String,
) -> Result<translations::Model> {
    let model = translations::ActiveModel {
        hash: Set(hash),
        body: Set(body),
        ..Default::default()
    };
    Ok(model.insert(db).await?)
}

/// Updates the body of an existing translation.
/// Returns `Ok(None)` if no translation with this hash exists.
pub async fn update_translation(
    db: &DatabaseConnection,
    hash: &str,
    body: String,
) -> Result<Option<translations::Model>> {
    let existing = translations::Entity::find()
        .filter(translations::Column::Hash.eq(hash))
        .one(db)
        .await?;

    let Some(model) = existing else {
        return Ok(None);
    };

    let mut active: translations::ActiveModel = model.into();
    active.body = Set(body);
    active.updated_at = Set(chrono::Utc::now().fixed_offset());

    Ok(Some(active.update(db).await?))
}

/// Deletes the translation for `hash`. Returns the number of affected rows.
pub async fn delete_translation(db: &DatabaseConnection, hash: &str) -> Result<u64> {
    let result = translations::Entity::delete_many()
        .filter(translations::Column::Hash.eq(hash))
        .exec(db)
        .await?;
    Ok(result.rows_affected)
}

/// Returns `(translated, total)` for the translatable blocks of a version.
pub async fn progress(db: &DatabaseConnection, version_id: i32) -> Result<(u64, u64)> {
    let translatable = ["heading", "paragraph", "quote", "list", "table"];

    let base = blocks::Entity::find()
        .inner_join(chapters::Entity)
        .filter(chapters::Column::VersionId.eq(version_id))
        .filter(blocks::Column::Kind.is_in(translatable));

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

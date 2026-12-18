use anyhow::Result;
use book_core::similarity;
use entity::{blocks, chapters, translations, users, versions};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    QueryOrder, QuerySelect, QueryTrait, Set,
};
use std::collections::{HashMap, HashSet};

pub const STATUS_DRAFT: &str = "draft";
pub const STATUS_REVIEWED: &str = "reviewed";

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

/// Returns `hash -> (Persian body, status)` for every hash that has a translation.
pub async fn translations_for(
    db: &DatabaseConnection,
    hashes: Vec<String>,
) -> Result<HashMap<String, (String, String)>> {
    let rows = translations::Entity::find()
        .filter(translations::Column::Hash.is_in(hashes))
        .all(db)
        .await?;

    Ok(rows
        .into_iter()
        .map(|row| (row.hash, (row.body, row.status)))
        .collect())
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
/// Editing the text resets the status to draft.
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
    active.status = Set(STATUS_DRAFT.to_string());
    active.updated_at = Set(chrono::Utc::now().fixed_offset());

    Ok(Some(active.update(db).await?))
}

/// Sets the status of a translation.
/// Returns `Ok(None)` if no translation with this hash exists.
pub async fn set_translation_status(
    db: &DatabaseConnection,
    hash: &str,
    status: &str,
) -> Result<Option<translations::Model>> {
    let existing = translations::Entity::find()
        .filter(translations::Column::Hash.eq(hash))
        .one(db)
        .await?;

    let Some(model) = existing else {
        return Ok(None);
    };

    let mut active: translations::ActiveModel = model.into();
    active.status = Set(status.to_string());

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

/// Deletes the translations of all the given hashes. Returns the number of affected rows.
pub async fn delete_translations(db: &DatabaseConnection, hashes: Vec<String>) -> Result<u64> {
    if hashes.is_empty() {
        return Ok(0);
    }

    let result = translations::Entity::delete_many()
        .filter(translations::Column::Hash.is_in(hashes))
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

/// A translation of an older version of a block, offered as a starting point.
pub struct Draft {
    pub old_source: String,
    pub body: String,
    pub score: f64,
}

/// Looks in the older versions of the same chapter for the block whose
/// text is most similar to `block` and that already has a translation.
/// Returns `None` if nothing is at least 50% similar.
pub async fn find_draft(db: &DatabaseConnection, block: &blocks::Model) -> Result<Option<Draft>> {
    let Some(chapter) = chapters::Entity::find_by_id(block.chapter_id)
        .one(db)
        .await?
    else {
        return Ok(None);
    };

    // Blocks that still exist in this chapter are not "old": never offer them.
    let live: HashSet<String> = blocks_of(db, chapter.id)
        .await?
        .into_iter()
        .map(|b| b.hash)
        .collect();

    // Same file name and same kind, but from other (older) versions.
    let candidates = blocks::Entity::find()
        .inner_join(chapters::Entity)
        .filter(chapters::Column::FileName.eq(chapter.file_name.as_str()))
        .filter(chapters::Column::VersionId.ne(chapter.version_id))
        .filter(blocks::Column::Kind.eq(block.kind.as_str()))
        .all(db)
        .await?;

    let hashes: Vec<String> = candidates
        .iter()
        .filter(|c| !live.contains(&c.hash))
        .map(|c| c.hash.clone())
        .collect();

    if hashes.is_empty() {
        return Ok(None);
    }

    let translations = translations_for(db, hashes).await?;

    let mut best: Option<Draft> = None;

    for candidate in candidates {
        let Some((body, _status)) = translations.get(&candidate.hash) else {
            continue;
        };

        let score = similarity(&block.source, &candidate.source);
        if score < 0.5 {
            continue;
        }

        if best.as_ref().is_none_or(|b| score > b.score) {
            best = Some(Draft {
                old_source: candidate.source,
                body: body.clone(),

                score,
            });
        }
    }

    Ok(best)
}

/// A translation whose block is not in the latest version anymore.
pub struct Orphan {
    pub hash: String,
    pub body: String,
    /// The English text it was written for (from an older version), if we still have it.
    pub old_source: Option<String>,
}

/// Translations whose hash does not appear in any block of the latest version.
pub async fn orphan_translations(db: &DatabaseConnection) -> Result<Vec<Orphan>> {
    let Some(version) = latest_version(db).await? else {
        return Ok(Vec::new());
    };

    // Subquery: the hashes of all blocks of the latest version.
    let live = blocks::Entity::find()
        .select_only()
        .column(blocks::Column::Hash)
        .inner_join(chapters::Entity)
        .filter(chapters::Column::VersionId.eq(version.id))
        .into_query();

    let rows = translations::Entity::find()
        .filter(translations::Column::Hash.not_in_subquery(live))
        .order_by_desc(translations::Column::UpdatedAt)
        .all(db)
        .await?;

    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let hashes: Vec<String> = rows.iter().map(|row| row.hash.clone()).collect();

    // Old versions are never deleted, so the old English text is still there.
    let old_blocks = blocks::Entity::find()
        .filter(blocks::Column::Hash.is_in(hashes))
        .order_by_desc(blocks::Column::Id)
        .all(db)
        .await?;

    let mut sources: HashMap<String, String> = HashMap::new();
    for block in old_blocks {
        sources.entry(block.hash).or_insert(block.source);
    }

    let orphans = rows
        .into_iter()
        .map(|row| Orphan {
            old_source: sources.get(&row.hash).cloned(),
            hash: row.hash,
            body: row.body,
        })
        .collect();

    Ok(orphans)
}

/// A translation that is still a draft and belongs to a block of the latest version.
pub struct ReviewItem {
    pub hash: String,
    pub body: String,
    /// The English text of the block.
    pub source: String,
    /// The chapter file, for example `ch04-01-what-is-ownership.md`.
    pub file_name: String,
}

/// All draft translations whose block is in the latest version, in book order.
/// (Drafts whose block is gone are "orphans" and live on the orphans page.)
pub async fn draft_translations(db: &DatabaseConnection) -> Result<Vec<ReviewItem>> {
    let Some(version) = latest_version(db).await? else {
        return Ok(Vec::new());
    };

    let drafts = translations::Entity::find()
        .filter(translations::Column::Status.eq(STATUS_DRAFT))
        .all(db)
        .await?;

    if drafts.is_empty() {
        return Ok(Vec::new());
    }

    let chapter_list = chapters_of(db, version.id).await?;
    let chapter_ids: Vec<i32> = chapter_list.iter().map(|c| c.id).collect();
    let hashes: Vec<String> = drafts.iter().map(|d| d.hash.clone()).collect();

    let mut found = blocks::Entity::find()
        .filter(blocks::Column::ChapterId.is_in(chapter_ids))
        .filter(blocks::Column::Hash.is_in(hashes))
        .all(db)
        .await?;

    let chapter_by_id: HashMap<i32, &chapters::Model> =
        chapter_list.iter().map(|c| (c.id, c)).collect();
    let body_by_hash: HashMap<String, String> =
        drafts.into_iter().map(|d| (d.hash, d.body)).collect();

    // Book order: chapter position first, then block position.
    found.sort_by_key(|b| {
        let chapter_position = chapter_by_id
            .get(&b.chapter_id)
            .map_or(i32::MAX, |c| c.position);

        (chapter_position, b.position)
    });

    // The same text can appear twice in the book; show it once.
    let mut seen: HashSet<String> = HashSet::new();
    let mut items = Vec::new();

    for block in found {
        let Some(chapter) = chapter_by_id.get(&block.chapter_id) else {
            continue;
        };

        let Some(body) = body_by_hash.get(&block.hash) else {
            continue;
        };

        if !seen.insert(block.hash.clone()) {
            continue;
        }

        items.push(ReviewItem {
            hash: block.hash,
            body: body.clone(),
            source: block.source,
            file_name: chapter.file_name.clone(),
        });
    }

    Ok(items)
}

// ---------- users ----------

pub async fn count_users(db: &DatabaseConnection) -> Result<u64> {
    Ok(users::Entity::find().count(db).await?)
}

pub async fn list_users(db: &DatabaseConnection) -> Result<Vec<users::Model>> {
    let rows = users::Entity::find()
        .order_by_asc(users::Column::Id)
        .all(db)
        .await?;

    Ok(rows)
}

pub async fn user_by_email(db: &DatabaseConnection, email: &str) -> Result<Option<users::Model>> {
    let row = users::Entity::find()
        .filter(users::Column::Email.eq(email))
        .one(db)
        .await?;

    Ok(row)
}

pub async fn create_user(
    db: &DatabaseConnection,
    email: String,
    password_hash: String,
    is_admin: bool,
) -> Result<users::Model> {
    let model = users::ActiveModel {
        email: Set(email),
        password_hash: Set(password_hash),
        is_admin: Set(is_admin),
        ..Default::default()
    };

    Ok(model.insert(db).await?)
}

/// Deletes a user (their sessions go away too, by the cascade).
pub async fn delete_user(db: &DatabaseConnection, id: i32) -> Result<u64> {
    let result = users::Entity::delete_by_id(id).exec(db).await?;

    Ok(result.rows_affected)
}

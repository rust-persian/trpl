use anyhow::Result;
use book_core::similarity;
use entity::{blocks, chapters, translations};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QuerySelect, QueryTrait};
use std::collections::{HashMap, HashSet};

use super::{
    STATUS_DRAFT,
    book::{chapters_of, latest_version},
    translations::translations_for,
};

/// A translation of an older version of a block, offered as a starting point.
pub struct Draft {
    pub old_source: String,
    pub body: String,
    pub score: f64,
}

/// Looks in the older versions of the same chapter for the block whose
/// text is most similar to `block` and that already has a translation.
/// Returns `None` if nothing is at least 50% similar.
///
/// The database does the filtering (with subqueries), so only the useful
/// rows are loaded into memory.
pub async fn find_draft(db: &DatabaseConnection, block: &blocks::Model) -> Result<Option<Draft>> {
    let Some(chapter) = chapters::Entity::find_by_id(block.chapter_id)
        .one(db)
        .await?
    else {
        return Ok(None);
    };

    // Blocks that still exist in this chapter are not "old": never offer them.
    let live = blocks::Entity::find()
        .select_only()
        .column(blocks::Column::Hash)
        .filter(blocks::Column::ChapterId.eq(chapter.id))
        .into_query();

    // Only blocks that really have a translation are useful.
    let translated = translations::Entity::find()
        .select_only()
        .column(translations::Column::Hash)
        .into_query();

    // Same file name and same kind, but from other (older) versions.
    let candidates = blocks::Entity::find()
        .inner_join(chapters::Entity)
        .filter(chapters::Column::FileName.eq(chapter.file_name.as_str()))
        .filter(chapters::Column::VersionId.ne(chapter.version_id))
        .filter(blocks::Column::Kind.eq(block.kind.as_str()))
        .filter(blocks::Column::Hash.not_in_subquery(live))
        .filter(blocks::Column::Hash.in_subquery(translated))
        .all(db)
        .await?;

    if candidates.is_empty() {
        return Ok(None);
    }

    let hashes: Vec<String> = candidates.iter().map(|c| c.hash.clone()).collect();
    let bodies = translations_for(db, hashes).await?;

    let mut best: Option<Draft> = None;

    for candidate in candidates {
        let Some((body, _status)) = bodies.get(&candidate.hash) else {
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

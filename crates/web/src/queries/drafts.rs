use anyhow::Result;
use book_core::similarity;
use entity::{blocks, chapters, translations};
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, QuerySelect, QueryTrait,
};
use std::collections::{HashMap, HashSet};

use super::{STATUS_DRAFT, book::latest_version, translations::translations_for};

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

/// One page of the draft list.
pub struct DraftPage {
    pub items: Vec<ReviewItem>,
    /// All drafts, not only the ones of this page.
    pub total: usize,
    /// The page that was really loaded (the list may have become shorter).
    pub page: usize,
    pub total_pages: usize,
}

/// `(block id, hash)` of every draft whose block is in the latest version,
/// in book order. A text that appears twice in the book is listed once.
///
/// Only two small columns are read, so this stays cheap with thousands of drafts.
/// (Drafts whose block is gone are "orphans" and live on the orphans page.)
async fn draft_blocks(db: &DatabaseConnection) -> Result<Vec<(i32, String)>> {
    let Some(version) = latest_version(db).await? else {
        return Ok(Vec::new());
    };

    let drafts = translations::Entity::find()
        .select_only()
        .column(translations::Column::Hash)
        .filter(translations::Column::Status.eq(STATUS_DRAFT))
        .into_query();

    let rows: Vec<(i32, String)> = blocks::Entity::find()
        .select_only()
        .column(blocks::Column::Id)
        .column(blocks::Column::Hash)
        .inner_join(chapters::Entity)
        .filter(chapters::Column::VersionId.eq(version.id))
        .filter(blocks::Column::Hash.in_subquery(drafts))
        .order_by_asc(chapters::Column::Position)
        .order_by_asc(blocks::Column::Position)
        .into_tuple()
        .all(db)
        .await?;

    let mut seen: HashSet<String> = HashSet::new();

    Ok(rows
        .into_iter()
        .filter(|(_, hash)| seen.insert(hash.clone()))
        .collect())
}

/// How many drafts wait for a review.
pub async fn count_drafts(db: &DatabaseConnection) -> Result<usize> {
    Ok(draft_blocks(db).await?.len())
}

/// Page `page` (counted from 1) of the drafts. The long texts are loaded only
/// for the rows of that page.
pub async fn draft_page(
    db: &DatabaseConnection,
    page: usize,
    per_page: usize,
) -> Result<DraftPage> {
    let all = draft_blocks(db).await?;
    let total = all.len();
    let total_pages = total.div_ceil(per_page).max(1);
    let page = page.clamp(1, total_pages);

    let wanted: Vec<(i32, String)> = all
        .into_iter()
        .skip((page - 1) * per_page)
        .take(per_page)
        .collect();

    let ids: Vec<i32> = wanted.iter().map(|(id, _)| *id).collect();
    let hashes: Vec<String> = wanted.iter().map(|(_, hash)| hash.clone()).collect();

    let mut found: HashMap<i32, (String, String)> = blocks::Entity::find()
        .find_also_related(chapters::Entity)
        .filter(blocks::Column::Id.is_in(ids))
        .all(db)
        .await?
        .into_iter()
        .filter_map(|(block, chapter)| Some((block.id, (block.source, chapter?.file_name))))
        .collect();

    let bodies = translations_for(db, hashes).await?;

    // `wanted` is already in book order.
    let items = wanted
        .into_iter()
        .filter_map(|(id, hash)| {
            let (source, file_name) = found.remove(&id)?;
            let (body, _status) = bodies.get(&hash)?;

            Some(ReviewItem {
                body: body.clone(),
                hash,
                source,
                file_name,
            })
        })
        .collect();

    Ok(DraftPage {
        items,
        total,
        page,
        total_pages,
    })
}

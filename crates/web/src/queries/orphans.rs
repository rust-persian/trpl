use anyhow::Result;
use entity::{blocks, chapters, translations};
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, QuerySelect, QueryTrait,
};
use std::collections::HashMap;

use super::book::latest_version;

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

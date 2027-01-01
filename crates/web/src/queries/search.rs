use std::collections::HashMap;

use anyhow::Result;
use entity::{blocks, chapters, translations};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};

/// Every block of one version, in book order (one query).
pub async fn all_blocks_of(db: &DatabaseConnection, version_id: i32) -> Result<Vec<blocks::Model>> {
    let rows = blocks::Entity::find()
        .inner_join(chapters::Entity)
        .filter(chapters::Column::VersionId.eq(version_id))
        .order_by_asc(chapters::Column::Position)
        .order_by_asc(blocks::Column::Position)
        .all(db)
        .await?;

    Ok(rows)
}

/// `hash -> Persian body` of every translation.
pub async fn all_translations(db: &DatabaseConnection) -> Result<HashMap<String, String>> {
    let rows = translations::Entity::find().all(db).await?;

    Ok(rows.into_iter().map(|row| (row.hash, row.body)).collect())
}

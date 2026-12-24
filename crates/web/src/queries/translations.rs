use anyhow::Result;
use entity::translations;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait, QueryFilter,
    Set,
};
use std::collections::HashMap;

use super::STATUS_DRAFT;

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

/// Works with a connection and also inside a transaction.
pub async fn translation_by_hash<C: ConnectionTrait>(
    db: &C,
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
    let Some(model) = translation_by_hash(db, hash).await? else {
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
pub async fn set_translation_status<C: ConnectionTrait>(
    db: &C,
    hash: &str,
    status: &str,
) -> Result<Option<translations::Model>> {
    let Some(model) = translation_by_hash(db, hash).await? else {
        return Ok(None);
    };

    let mut active: translations::ActiveModel = model.into();
    active.status = Set(status.to_string());

    Ok(Some(active.update(db).await?))
}

/// Deletes the translation for `hash`. Returns the number of affected rows.
/// Works with a connection and also inside a transaction.
pub async fn delete_translation<C: ConnectionTrait>(db: &C, hash: &str) -> Result<u64> {
    let result = translations::Entity::delete_many()
        .filter(translations::Column::Hash.eq(hash))
        .exec(db)
        .await?;

    Ok(result.rows_affected)
}

/// Deletes the translations of all the given hashes. Returns the number of affected rows.
pub async fn delete_translations<C: ConnectionTrait>(db: &C, hashes: Vec<String>) -> Result<u64> {
    if hashes.is_empty() {
        return Ok(0);
    }

    let result = translations::Entity::delete_many()
        .filter(translations::Column::Hash.is_in(hashes))
        .exec(db)
        .await?;

    Ok(result.rows_affected)
}

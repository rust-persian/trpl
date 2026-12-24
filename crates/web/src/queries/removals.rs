//! Deleting something that is also in the repository.
//!
//! The deletion and its line in `repo_removals` are saved together, so the
//! publisher always knows who removed what, and can remove it from the
//! repository too.

use anyhow::Result;
use entity::repo_removals;
use sea_orm::{ActiveModelTrait, ConnectionTrait, DatabaseConnection, Set, TransactionTrait};

use super::{
    projects::{delete_project, project_by_id},
    translations::{delete_translation, delete_translations},
};

const REMOVAL_TRANSLATION: &str = "translation";
pub const REMOVAL_PROJECT: &str = "project";

/// Writes one line: "`target` must leave the repository".
/// Pass a transaction as `db`, next to the change that causes it.
pub async fn record_removal<C: ConnectionTrait>(
    db: &C,
    actor_id: i32,
    kind: &str,
    target: &str,
) -> Result<()> {
    repo_removals::ActiveModel {
        kind: Set(kind.to_string()),
        target: Set(target.to_string()),
        actor_id: Set(Some(actor_id)),
        ..Default::default()
    }
    .insert(db)
    .await?;

    Ok(())
}

/// A staff member deletes one translation.
pub async fn delete_translation_as_staff(
    db: &DatabaseConnection,
    user_id: i32,
    hash: &str,
) -> Result<u64> {
    let txn = db.begin().await?;

    let deleted = delete_translation(&txn, hash).await?;

    if deleted > 0 {
        record_removal(&txn, user_id, REMOVAL_TRANSLATION, hash).await?;
    }

    txn.commit().await?;

    Ok(deleted)
}

/// A staff member deletes many translations at once (the orphans page).
pub async fn delete_translations_as_staff(
    db: &DatabaseConnection,
    user_id: i32,
    hashes: Vec<String>,
) -> Result<u64> {
    if hashes.is_empty() {
        return Ok(0);
    }

    let txn = db.begin().await?;

    for hash in &hashes {
        record_removal(&txn, user_id, REMOVAL_TRANSLATION, hash).await?;
    }

    let deleted = delete_translations(&txn, hashes).await?;

    txn.commit().await?;

    Ok(deleted)
}

/// A staff member deletes a project. Its slug is what the repository knows.
pub async fn delete_project_as_staff(
    db: &DatabaseConnection,
    user_id: i32,
    id: i32,
) -> Result<u64> {
    let txn = db.begin().await?;

    let Some(project) = project_by_id(&txn, id).await? else {
        return Ok(0);
    };

    let deleted = delete_project(&txn, id).await?;

    record_removal(&txn, user_id, REMOVAL_PROJECT, &project.slug).await?;

    txn.commit().await?;

    Ok(deleted)
}

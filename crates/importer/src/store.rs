use crate::mdbook::Chapter;
use anyhow::Result;
use book_core::{Block, link_definitions, split_blocks};
use entity::{blocks, chapters, versions};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DatabaseTransaction, EntityTrait,
    QueryFilter, Set, TransactionTrait, prelude::DateTimeWithTimeZone,
};

/// Returns `true` if this upstream commit is already imported.
pub async fn version_exists(db: &DatabaseConnection, commit_sha: &str) -> Result<bool> {
    let version = versions::Entity::find()
        .filter(versions::Column::CommitSha.eq(commit_sha))
        .one(db)
        .await?;

    Ok(version.is_some())
}

/// Fills in the commit date of an already imported version.
pub async fn set_commit_date(
    db: &DatabaseConnection,
    commit_sha: &str,
    committed_at: DateTimeWithTimeZone,
) -> Result<()> {
    let version = versions::Entity::find()
        .filter(versions::Column::CommitSha.eq(commit_sha))
        .one(db)
        .await?;

    let Some(version) = version else {
        return Ok(());
    };

    let mut active: versions::ActiveModel = version.into();
    active.committed_at = Set(Some(committed_at));
    active.update(db).await?;

    Ok(())
}

/// Saves a version with all its chapters and blocks, atomically.
pub async fn save_version(
    db: &DatabaseConnection,
    commit_sha: &str,
    committed_at: DateTimeWithTimeZone,
    chapters: &[Chapter],
) -> Result<()> {
    let db_transaction = db.begin().await?;

    let version = versions::ActiveModel {
        commit_sha: Set(commit_sha.to_string()),
        committed_at: Set(Some(committed_at)),
        ..Default::default()
    }
    .insert(&db_transaction)
    .await?;

    for chapter in chapters {
        let chapter_id = insert_chapter(&db_transaction, version.id, chapter).await?;
        let blocks = split_blocks(chapter.markdown());
        insert_blocks(&db_transaction, chapter_id, &blocks).await?;
    }

    db_transaction.commit().await?;

    Ok(())
}

/// Inserts one chapter and returns its id.
async fn insert_chapter(
    txn: &DatabaseTransaction,
    version_id: i32,
    chapter: &Chapter,
) -> Result<i32> {
    let model = chapters::ActiveModel {
        version_id: Set(version_id),
        file_name: Set(chapter.file_name().to_string()),
        position: Set(i32::try_from(chapter.position())?),
        link_definitions: Set(link_definitions(chapter.markdown())),
        ..Default::default()
    }
    .insert(txn)
    .await?;

    Ok(model.id)
}

/// Inserts all blocks of a chapter with a single query.
async fn insert_blocks(txn: &DatabaseTransaction, chapter_id: i32, blocks: &[Block]) -> Result<()> {
    if blocks.is_empty() {
        return Ok(());
    }

    let mut models = Vec::with_capacity(blocks.len());

    for block in blocks {
        models.push(blocks::ActiveModel {
            chapter_id: Set(chapter_id),
            kind: Set(block.kind().as_str().to_string()),
            position: Set(i32::try_from(block.position())?),
            source: Set(block.source().to_string()),
            hash: Set(block.hash().to_string()),
            ..Default::default()
        })
    }

    blocks::Entity::insert_many(models).exec(txn).await?;

    Ok(())
}

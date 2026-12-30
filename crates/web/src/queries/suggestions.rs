use anyhow::Result;
use entity::{translation_suggestions as suggestions, translations};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set, TransactionTrait,
};

use super::{STATUS_REVIEWED, set_translation_status, translation_by_hash};

pub const SUGGESTION_PENDING: &str = "pending";
pub const SUGGESTION_APPROVED: &str = "approved";
pub const SUGGESTION_REJECTED: &str = "rejected";

/// The pending suggestion of this author for this block, if there is one.
/// (The database allows only one per author and block.)
pub async fn pending_suggestion_of(
    db: &DatabaseConnection,
    author_id: i32,
    hash: &str,
) -> Result<Option<suggestions::Model>> {
    let row = suggestions::Entity::find()
        .filter(suggestions::Column::AuthorId.eq(author_id))
        .filter(suggestions::Column::BlockHash.eq(hash))
        .filter(suggestions::Column::Status.eq(SUGGESTION_PENDING))
        .one(db)
        .await?;

    Ok(row)
}

/// The hashes of the blocks that have a waiting suggestion of this author.
pub async fn pending_hashes_of(db: &DatabaseConnection, author_id: i32) -> Result<Vec<String>> {
    let hashes = suggestions::Entity::find()
        .select_only()
        .column(suggestions::Column::BlockHash)
        .filter(suggestions::Column::AuthorId.eq(author_id))
        .filter(suggestions::Column::Status.eq(SUGGESTION_PENDING))
        .into_tuple()
        .all(db)
        .await?;

    Ok(hashes)
}

pub async fn count_pending_of(db: &DatabaseConnection, author_id: i32) -> Result<u64> {
    let count = suggestions::Entity::find()
        .filter(suggestions::Column::AuthorId.eq(author_id))
        .filter(suggestions::Column::Status.eq(SUGGESTION_PENDING))
        .count(db)
        .await?;

    Ok(count)
}

pub async fn count_pending(db: &DatabaseConnection) -> Result<u64> {
    let count = suggestions::Entity::find()
        .filter(suggestions::Column::Status.eq(SUGGESTION_PENDING))
        .count(db)
        .await?;

    Ok(count)
}

/// Saves a suggestion: a second one for the same block replaces the text
/// of the pending one, so a contributor can fix a typo before the review.
pub async fn save_suggestion(
    db: &DatabaseConnection,
    author_id: i32,
    hash: &str,
    body: String,
) -> Result<suggestions::Model> {
    if let Some(existing) = pending_suggestion_of(db, author_id, hash).await? {
        let mut active: suggestions::ActiveModel = existing.into();
        active.body = Set(body);

        return Ok(active.update(db).await?);
    }

    let model = suggestions::ActiveModel {
        block_hash: Set(hash.to_string()),
        body: Set(body),
        author_id: Set(Some(author_id)),
        status: Set(SUGGESTION_PENDING.to_string()),
        ..Default::default()
    };

    Ok(model.insert(db).await?)
}

/// The newest suggestions of one author (the "my suggestions" page).
pub async fn suggestions_of(
    db: &DatabaseConnection,
    author_id: i32,
) -> Result<Vec<suggestions::Model>> {
    let rows = suggestions::Entity::find()
        .filter(suggestions::Column::AuthorId.eq(author_id))
        .order_by_desc(suggestions::Column::Id)
        .limit(100)
        .all(db)
        .await?;

    Ok(rows)
}

/// An author takes back one of their own pending suggestions.
pub async fn withdraw_suggestion(db: &DatabaseConnection, author_id: i32, id: i32) -> Result<u64> {
    let result = suggestions::Entity::delete_many()
        .filter(suggestions::Column::Id.eq(id))
        .filter(suggestions::Column::AuthorId.eq(author_id))
        .filter(suggestions::Column::Status.eq(SUGGESTION_PENDING))
        .exec(db)
        .await?;

    Ok(result.rows_affected)
}

/// The review queue: oldest first, so nobody waits forever.
pub async fn pending_suggestions(
    db: &DatabaseConnection,
    limit: u64,
) -> Result<Vec<suggestions::Model>> {
    let rows = suggestions::Entity::find()
        .filter(suggestions::Column::Status.eq(SUGGESTION_PENDING))
        .order_by_asc(suggestions::Column::Id)
        .limit(limit)
        .all(db)
        .await?;

    Ok(rows)
}

/// Reads one suggestion and locks its row until the end of the transaction
/// (`SELECT ... FOR UPDATE`). Two admins who click at the same moment
/// cannot both approve it: the second waits, then sees it is no longer pending.
pub async fn lock_suggestion<C: ConnectionTrait>(
    db: &C,
    id: i32,
) -> Result<Option<suggestions::Model>> {
    let row = suggestions::Entity::find_by_id(id)
        .lock_exclusive()
        .one(db)
        .await?;

    Ok(row)
}

/// Writes the decision of the reviewer on the suggestion.
pub async fn review_suggestion<C: ConnectionTrait>(
    db: &C,
    suggestion: suggestions::Model,
    status: &str,
    reviewer_id: i32,
    note: Option<String>,
) -> Result<suggestions::Model> {
    let mut active: suggestions::ActiveModel = suggestion.into();
    active.status = Set(status.to_string());
    active.reviewer_id = Set(Some(reviewer_id));
    active.reviewed_at = Set(Some(chrono::Utc::now().fixed_offset()));
    active.review_note = Set(note);

    Ok(active.update(db).await?)
}

/// Puts an approved text into the book: updates the translation of the
/// block (or creates it) and marks it as reviewed.
pub async fn apply_translation<C: ConnectionTrait>(db: &C, hash: &str, body: &str) -> Result<()> {
    let existing = translations::Entity::find()
        .filter(translations::Column::Hash.eq(hash))
        .one(db)
        .await?;

    match existing {
        Some(model) => {
            let mut active: translations::ActiveModel = model.into();
            active.body = Set(body.to_string());
            active.status = Set(STATUS_REVIEWED.to_string());
            active.updated_at = Set(chrono::Utc::now().fixed_offset());
            active.update(db).await?;
        }
        None => {
            translations::ActiveModel {
                hash: Set(hash.to_string()),
                body: Set(body.to_string()),
                status: Set(STATUS_REVIEWED.to_string()),
                ..Default::default()
            }
            .insert(db)
            .await?;
        }
    }

    Ok(())
}

/// A change that a staff member made directly leaves the same trail as a
/// suggestion: an "approved" line (author, reviewer, time). Author and
/// reviewer are the same person. The publisher commits it to the repository.
async fn record_direct_translation<C: ConnectionTrait>(
    db: &C,
    user_id: i32,
    hash: &str,
    body: &str,
) -> Result<()> {
    suggestions::ActiveModel {
        block_hash: Set(hash.to_string()),
        body: Set(body.to_string()),
        author_id: Set(Some(user_id)),
        status: Set(SUGGESTION_APPROVED.to_string()),
        reviewer_id: Set(Some(user_id)),
        reviewed_at: Set(Some(chrono::Utc::now().fixed_offset())),
        ..Default::default()
    }
    .insert(db)
    .await?;

    Ok(())
}

/// A staff member sets the status of a translation (draft or reviewed).
/// The moment a draft becomes "reviewed" it is recorded, in the same
/// transaction, so it goes to the repository. A draft never does.
pub async fn set_status_as_staff(
    db: &DatabaseConnection,
    user_id: i32,
    hash: &str,
    status: &str,
) -> Result<()> {
    let txn = db.begin().await?;

    let Some(current) = translation_by_hash(&txn, hash).await? else {
        return Ok(());
    };

    set_translation_status(&txn, hash, status).await?;

    if status == STATUS_REVIEWED && current.status != STATUS_REVIEWED {
        record_direct_translation(&txn, user_id, hash, &current.body).await?;
    }

    txn.commit().await?;

    Ok(())
}

/// The reviewer changed the text before approving it. The text the
/// contributor wrote is kept in `original_body`, so nothing is lost, and the
/// author stays the contributor.
pub async fn edit_suggestion<C: ConnectionTrait>(
    db: &C,
    suggestion: suggestions::Model,
    new_body: String,
) -> Result<suggestions::Model> {
    let original = suggestion
        .original_body
        .clone()
        .unwrap_or_else(|| suggestion.body.clone());

    let mut active: suggestions::ActiveModel = suggestion.into();
    active.original_body = Set(Some(original));
    active.body = Set(new_body);

    Ok(active.update(db).await?)
}

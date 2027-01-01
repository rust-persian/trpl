use anyhow::Result;
use entity::{project_suggestions as suggestions, projects};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};

use super::{ProjectInput, SUGGESTION_APPROVED, SUGGESTION_PENDING};

/// The pending suggestion of this author for this project, if there is one.
/// (The database allows only one per author and project.)
pub async fn pending_project_suggestion_of(
    db: &DatabaseConnection,
    author_id: i32,
    project_id: i32,
) -> Result<Option<suggestions::Model>> {
    let row = suggestions::Entity::find()
        .filter(suggestions::Column::AuthorId.eq(author_id))
        .filter(suggestions::Column::ProjectId.eq(project_id))
        .filter(suggestions::Column::Status.eq(SUGGESTION_PENDING))
        .one(db)
        .await?;

    Ok(row)
}

pub async fn count_pending_project_suggestions_of(
    db: &DatabaseConnection,
    author_id: i32,
) -> Result<u64> {
    let count = suggestions::Entity::find()
        .filter(suggestions::Column::AuthorId.eq(author_id))
        .filter(suggestions::Column::Status.eq(SUGGESTION_PENDING))
        .count(db)
        .await?;

    Ok(count)
}

pub async fn count_pending_project_suggestions(db: &DatabaseConnection) -> Result<u64> {
    let count = suggestions::Entity::find()
        .filter(suggestions::Column::Status.eq(SUGGESTION_PENDING))
        .count(db)
        .await?;

    Ok(count)
}

/// Saves a suggestion. A second one for the same project replaces the
/// waiting one. The slug is not part of a suggestion: it never changes.
pub async fn save_project_suggestion(
    db: &DatabaseConnection,
    author_id: i32,
    project_id: i32,
    input: &ProjectInput,
) -> Result<suggestions::Model> {
    if let Some(existing) = pending_project_suggestion_of(db, author_id, project_id).await? {
        let mut active: suggestions::ActiveModel = existing.into();
        active.title = Set(input.title.clone());
        active.summary = Set(input.summary.clone());
        active.difficulty = Set(input.difficulty.clone());
        active.prerequisites = Set(input.prerequisites.clone());
        active.crates = Set(input.crates.clone());
        active.body = Set(input.body.clone());

        return Ok(active.update(db).await?);
    }

    let model = suggestions::ActiveModel {
        project_id: Set(project_id),
        title: Set(input.title.clone()),
        summary: Set(input.summary.clone()),
        difficulty: Set(input.difficulty.clone()),
        prerequisites: Set(input.prerequisites.clone()),
        crates: Set(input.crates.clone()),
        body: Set(input.body.clone()),
        author_id: Set(Some(author_id)),
        status: Set(SUGGESTION_PENDING.to_string()),
        ..Default::default()
    };

    Ok(model.insert(db).await?)
}

/// The newest project suggestions of one author.
pub async fn project_suggestions_of(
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
pub async fn withdraw_project_suggestion(
    db: &DatabaseConnection,
    author_id: i32,
    id: i32,
) -> Result<u64> {
    let result = suggestions::Entity::delete_many()
        .filter(suggestions::Column::Id.eq(id))
        .filter(suggestions::Column::AuthorId.eq(author_id))
        .filter(suggestions::Column::Status.eq(SUGGESTION_PENDING))
        .exec(db)
        .await?;

    Ok(result.rows_affected)
}

/// The review queue: oldest first.
pub async fn pending_project_suggestions(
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

/// Reads one suggestion and locks its row until the end of the transaction,
/// so two reviewers cannot decide on it at the same moment.
pub async fn lock_project_suggestion<C: ConnectionTrait>(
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
pub async fn review_project_suggestion<C: ConnectionTrait>(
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

/// Puts an approved suggestion into the project (everything except the slug).
pub async fn apply_project_suggestion<C: ConnectionTrait>(
    db: &C,
    suggestion: &suggestions::Model,
) -> Result<()> {
    let Some(project) = projects::Entity::find_by_id(suggestion.project_id)
        .one(db)
        .await?
    else {
        return Ok(());
    };

    let mut active: projects::ActiveModel = project.into();
    active.title = Set(suggestion.title.clone());
    active.summary = Set(suggestion.summary.clone());
    active.difficulty = Set(suggestion.difficulty.clone());
    active.prerequisites = Set(suggestion.prerequisites.clone());
    active.crates = Set(suggestion.crates.clone());
    active.body = Set(suggestion.body.clone());
    active.updated_at = Set(chrono::Utc::now().fixed_offset());
    active.update(db).await?;

    Ok(())
}

/// Is there an approved change of this project that is not in the repository yet?
pub async fn has_uncommitted_project<C: ConnectionTrait>(db: &C, project_id: i32) -> Result<bool> {
    let count = suggestions::Entity::find()
        .filter(suggestions::Column::ProjectId.eq(project_id))
        .filter(suggestions::Column::Status.eq(SUGGESTION_APPROVED))
        .filter(suggestions::Column::CommitSha.is_null())
        .count(db)
        .await?;

    Ok(count > 0)
}

/// A project that a staff member created or saved directly leaves the same
/// trail as a suggestion (author and reviewer are the same person).
///
/// Saving often is normal (Ctrl+Enter), so while the earlier line of the
/// same person and project is not in the repository yet, it is updated
/// instead of adding a new one: many saves become one commit.
pub async fn record_direct_project<C: ConnectionTrait>(
    db: &C,
    user_id: i32,
    project: &projects::Model,
) -> Result<()> {
    let waiting = suggestions::Entity::find()
        .filter(suggestions::Column::ProjectId.eq(project.id))
        .filter(suggestions::Column::AuthorId.eq(user_id))
        .filter(suggestions::Column::ReviewerId.eq(user_id))
        .filter(suggestions::Column::Status.eq(SUGGESTION_APPROVED))
        .filter(suggestions::Column::CommitSha.is_null())
        .one(db)
        .await?;

    let now = chrono::Utc::now().fixed_offset();

    match waiting {
        Some(existing) => {
            let mut active: suggestions::ActiveModel = existing.into();
            active.title = Set(project.title.clone());
            active.summary = Set(project.summary.clone());
            active.difficulty = Set(project.difficulty.clone());
            active.prerequisites = Set(project.prerequisites.clone());
            active.crates = Set(project.crates.clone());
            active.body = Set(project.body.clone());
            active.reviewed_at = Set(Some(now));
            active.update(db).await?;
        }
        None => {
            suggestions::ActiveModel {
                project_id: Set(project.id),
                title: Set(project.title.clone()),
                summary: Set(project.summary.clone()),
                difficulty: Set(project.difficulty.clone()),
                prerequisites: Set(project.prerequisites.clone()),
                crates: Set(project.crates.clone()),
                body: Set(project.body.clone()),
                author_id: Set(Some(user_id)),
                status: Set(SUGGESTION_APPROVED.to_string()),
                reviewer_id: Set(Some(user_id)),
                reviewed_at: Set(Some(now)),
                ..Default::default()
            }
            .insert(db)
            .await?;
        }
    }

    Ok(())
}

/// The reviewer changed the project text before approving it (same rule as
/// for translations: the contributor's text stays in `original_body`).
pub async fn edit_project_suggestion<C: ConnectionTrait>(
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

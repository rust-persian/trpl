use anyhow::Result;
use entity::projects;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait, QueryFilter,
    QueryOrder, QuerySelect, Set, TransactionTrait,
};

use super::{
    audit::log_action,
    project_suggestions::{has_uncommitted_project, record_direct_project},
    removals::{REMOVAL_PROJECT, record_removal},
};

/// The difficulty keys stored in the database, from easiest to hardest.
pub const DIFFICULTIES: [&str; 3] = ["easy", "medium", "hard"];

/// Position of a difficulty in `DIFFICULTIES` (used to sort the cards).
/// An unknown value goes last.
pub fn difficulty_rank(key: &str) -> usize {
    DIFFICULTIES
        .iter()
        .position(|d| *d == key)
        .unwrap_or(DIFFICULTIES.len())
}

/// The cleaned and validated values of the project form.
pub struct ProjectInput {
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub difficulty: String,
    /// Chapter file names, one per line.
    pub prerequisites: String,
    /// External crates, one per line: `name|version|reason`.
    pub crates: String,
    pub body: String,
}

pub async fn list_projects(db: &DatabaseConnection) -> Result<Vec<projects::Model>> {
    let rows = projects::Entity::find()
        .order_by_asc(projects::Column::Id)
        .all(db)
        .await?;

    Ok(rows)
}

/// What readers may see: drafts are left out.
pub async fn list_published_projects(db: &DatabaseConnection) -> Result<Vec<projects::Model>> {
    let rows = projects::Entity::find()
        .filter(projects::Column::Published.eq(true))
        .order_by_asc(projects::Column::Id)
        .all(db)
        .await?;

    Ok(rows)
}

/// Publishes a draft, or turns a published project back into a draft.
/// Returns `false` if no project with this id exists.
pub async fn set_project_published(
    db: &DatabaseConnection,
    actor_id: i32,
    id: i32,
    published: bool,
) -> Result<bool> {
    // The change, its trail and the log line are saved together or not at all.
    let txn = db.begin().await?;

    // The lock makes a double click wait, so it is handled only once.
    let Some(model) = projects::Entity::find_by_id(id)
        .lock_exclusive()
        .one(&txn)
        .await?
    else {
        return Ok(false);
    };

    if model.published == published {
        return Ok(true);
    }

    let mut active: projects::ActiveModel = model.into();
    active.published = Set(published);
    let project = active.update(&txn).await?;

    let action = if published {
        // The publisher needs a line to commit. Saves made while it was a
        // draft are still waiting; if there is none, add one.
        if !has_uncommitted_project(&txn, id).await? {
            record_direct_project(&txn, actor_id, &project).await?;
        }

        "project.published"
    } else {
        // The file must leave the repository.
        record_removal(&txn, actor_id, REMOVAL_PROJECT, &project.slug).await?;

        "project.unpublished"
    };

    log_action(
        &txn,
        Some(actor_id),
        action,
        "project",
        &id.to_string(),
        &project.slug,
    )
    .await?;

    txn.commit().await?;

    Ok(true)
}

pub async fn project_by_slug(
    db: &DatabaseConnection,
    slug: &str,
) -> Result<Option<projects::Model>> {
    let row = projects::Entity::find()
        .filter(projects::Column::Slug.eq(slug))
        .one(db)
        .await?;

    Ok(row)
}

pub async fn project_by_id<C: ConnectionTrait>(db: &C, id: i32) -> Result<Option<projects::Model>> {
    Ok(projects::Entity::find_by_id(id).one(db).await?)
}

pub async fn create_project<C: ConnectionTrait>(
    db: &C,
    input: ProjectInput,
) -> Result<projects::Model> {
    let model = projects::ActiveModel {
        slug: Set(input.slug),
        title: Set(input.title),
        summary: Set(input.summary),
        difficulty: Set(input.difficulty),
        prerequisites: Set(input.prerequisites),
        crates: Set(input.crates),
        body: Set(input.body),
        ..Default::default()
    };

    Ok(model.insert(db).await?)
}

/// Returns `Ok(None)` if no project with this id exists.
pub async fn update_project<C: ConnectionTrait>(
    db: &C,
    id: i32,
    input: ProjectInput,
) -> Result<Option<projects::Model>> {
    let Some(model) = project_by_id(db, id).await? else {
        return Ok(None);
    };

    let mut active: projects::ActiveModel = model.into();
    active.slug = Set(input.slug);
    active.title = Set(input.title);
    active.summary = Set(input.summary);
    active.difficulty = Set(input.difficulty);
    active.prerequisites = Set(input.prerequisites);
    active.crates = Set(input.crates);
    active.body = Set(input.body);
    active.updated_at = Set(chrono::Utc::now().fixed_offset());

    Ok(Some(active.update(db).await?))
}

/// Returns the number of deleted rows.
/// Works with a connection and also inside a transaction.
pub async fn delete_project<C: ConnectionTrait>(db: &C, id: i32) -> Result<u64> {
    let result = projects::Entity::delete_by_id(id).exec(db).await?;

    Ok(result.rows_affected)
}

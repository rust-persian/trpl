use anyhow::Result;
use entity::projects;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait, QueryFilter,
    QueryOrder, Set,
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

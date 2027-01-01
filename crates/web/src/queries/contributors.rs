//! Who worked on the book and on the projects, for the two public pages.

use std::collections::HashMap;

use anyhow::Result;
use entity::{project_suggestions, projects, translation_suggestions, users};
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QuerySelect,
};

use super::{ROLE_BLOCKED, ROLE_OWNER, SUGGESTION_APPROVED};

/// (author, reviewer) of one approved suggestion.
type Pair = (Option<i32>, Option<i32>);

/// The people who wrote or reviewed a translation.
pub async fn translation_contributors(db: &DatabaseConnection) -> Result<Vec<users::Model>> {
    let pairs = translation_suggestions::Entity::find()
        .select_only()
        .column(translation_suggestions::Column::AuthorId)
        .column(translation_suggestions::Column::ReviewerId)
        .filter(translation_suggestions::Column::Status.eq(SUGGESTION_APPROVED))
        .into_tuple::<Pair>()
        .all(db)
        .await?;

    ranked_users(db, &pairs).await
}

/// The people who wrote or reviewed a project.
pub async fn project_contributors(db: &DatabaseConnection) -> Result<Vec<users::Model>> {
    // A draft is not public yet, so its authors are not listed for it.
    let published: Vec<i32> = projects::Entity::find()
        .select_only()
        .column(projects::Column::Id)
        .filter(projects::Column::Published.eq(true))
        .into_tuple()
        .all(db)
        .await?;

    let pairs = project_suggestions::Entity::find()
        .select_only()
        .column(project_suggestions::Column::AuthorId)
        .column(project_suggestions::Column::ReviewerId)
        .filter(project_suggestions::Column::Status.eq(SUGGESTION_APPROVED))
        .filter(project_suggestions::Column::ProjectId.is_in(published))
        .into_tuple::<Pair>()
        .all(db)
        .await?;

    ranked_users(db, &pairs).await
}

/// The owner comes first (and is always listed), then the others: more
/// contributions first. A blocked user is not listed.
async fn ranked_users(db: &DatabaseConnection, pairs: &[Pair]) -> Result<Vec<users::Model>> {
    let mut scores: HashMap<i32, u32> = HashMap::new();

    for (author, reviewer) in pairs {
        if let Some(author) = author {
            *scores.entry(*author).or_default() += 1;
        }

        // A review counts only when somebody else wrote the text.
        if let Some(reviewer) = reviewer
            && Some(*reviewer) != *author
        {
            *scores.entry(*reviewer).or_default() += 1;
        }
    }

    let mut rows = users::Entity::find()
        .filter(users::Column::Role.ne(ROLE_BLOCKED))
        .all(db)
        .await?;

    rows.retain(|user| user.role == ROLE_OWNER || scores.contains_key(&user.id));

    // `false` sorts before `true`, so the owner is first.
    rows.sort_by_key(|user| {
        let score = scores.get(&user.id).copied().unwrap_or(0);

        (user.role != ROLE_OWNER, std::cmp::Reverse(score), user.id)
    });

    Ok(rows)
}

/// Is there a user with this GitHub account?
pub async fn is_github_user(db: &DatabaseConnection, github_id: i64) -> Result<bool> {
    let count = users::Entity::find()
        .filter(users::Column::GithubId.eq(github_id))
        .count(db)
        .await?;

    Ok(count > 0)
}

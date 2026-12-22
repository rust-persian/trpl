use anyhow::Result;
use entity::{sessions, users};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, Set,
};

/// The roles. The owner is one person only (the database enforces it).
/// A blocked user cannot log in.
pub const ROLE_OWNER: &str = "owner";
pub const ROLE_ADMIN: &str = "admin";
pub const ROLE_CONTRIBUTOR: &str = "contributor";
pub const ROLE_BLOCKED: &str = "blocked";

/// Staff = owner or admin: they may enter the admin pages.
pub fn is_staff(role: &str) -> bool {
    role == ROLE_OWNER || role == ROLE_ADMIN
}

/// What to show for a user: `@github-login`, or the email.
pub fn display_name(user: &users::Model) -> String {
    match (&user.github_login, &user.email) {
        (Some(login), _) => format!("@{login}"),
        (None, Some(email)) => email.clone(),
        (None, None) => format!("#{}", user.id),
    }
}

pub async fn count_users(db: &DatabaseConnection) -> Result<u64> {
    Ok(users::Entity::find().count(db).await?)
}

pub async fn list_users(db: &DatabaseConnection) -> Result<Vec<users::Model>> {
    let rows = users::Entity::find()
        .order_by_asc(users::Column::Id)
        .all(db)
        .await?;

    Ok(rows)
}

pub async fn user_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<users::Model>> {
    Ok(users::Entity::find_by_id(id).one(db).await?)
}

pub async fn user_by_email(db: &DatabaseConnection, email: &str) -> Result<Option<users::Model>> {
    let row = users::Entity::find()
        .filter(users::Column::Email.eq(email))
        .one(db)
        .await?;

    Ok(row)
}

/// A user who logs in with an email and a password.
pub async fn create_user(
    db: &DatabaseConnection,
    email: String,
    password_hash: String,
    role: &str,
) -> Result<users::Model> {
    let model = users::ActiveModel {
        email: Set(Some(email)),
        password_hash: Set(Some(password_hash)),
        role: Set(role.to_string()),
        ..Default::default()
    };

    Ok(model.insert(db).await?)
}

/// Finds (or creates) the user of a GitHub account, after GitHub said who it is.
///
/// 1. A known GitHub id: the same user (we only refresh the login name,
///    because people can rename their GitHub account).
/// 2. The owner's own GitHub id, seen for the first time: it is attached
///    to the existing owner row (once).
/// 3. Anybody else: a new contributor.
pub async fn sign_in_github_user(
    db: &DatabaseConnection,
    github_id: i64,
    login: &str,
    owner_github_id: Option<i64>,
) -> Result<users::Model> {
    let known = users::Entity::find()
        .filter(users::Column::GithubId.eq(github_id))
        .one(db)
        .await?;

    if let Some(user) = known {
        if user.github_login.as_deref() != Some(login) {
            let mut active: users::ActiveModel = user.into();
            active.github_login = Set(Some(login.to_string()));

            return Ok(active.update(db).await?);
        }

        return Ok(user);
    }

    if owner_github_id == Some(github_id) {
        let owner = users::Entity::find()
            .filter(users::Column::Role.eq(ROLE_OWNER))
            .filter(users::Column::GithubId.is_null())
            .one(db)
            .await?;

        if let Some(owner) = owner {
            let mut active: users::ActiveModel = owner.into();
            active.github_id = Set(Some(github_id));
            active.github_login = Set(Some(login.to_string()));

            return Ok(active.update(db).await?);
        }
    }

    let model = users::ActiveModel {
        github_id: Set(Some(github_id)),
        github_login: Set(Some(login.to_string())),
        role: Set(ROLE_CONTRIBUTOR.to_string()),
        ..Default::default()
    };

    Ok(model.insert(db).await?)
}

/// The next three functions take any connection, so they can run inside
/// a transaction together with `log_action`.
pub async fn set_user_role<C: ConnectionTrait>(db: &C, id: i32, role: &str) -> Result<()> {
    let Some(user) = users::Entity::find_by_id(id).one(db).await? else {
        return Ok(());
    };

    let mut active: users::ActiveModel = user.into();
    active.role = Set(role.to_string());
    active.update(db).await?;

    Ok(())
}

/// Logs the user out everywhere (used when the user is blocked).
pub async fn delete_sessions_of<C: ConnectionTrait>(db: &C, user_id: i32) -> Result<()> {
    sessions::Entity::delete_many()
        .filter(sessions::Column::UserId.eq(user_id))
        .exec(db)
        .await?;

    Ok(())
}

/// Deletes a user (their sessions go away too, by the cascade).
pub async fn delete_user<C: ConnectionTrait>(db: &C, id: i32) -> Result<u64> {
    let result = users::Entity::delete_by_id(id).exec(db).await?;

    Ok(result.rows_affected)
}

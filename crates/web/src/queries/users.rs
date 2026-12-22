use anyhow::Result;
use entity::users;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    QueryOrder, Set,
};

/// The three roles. The owner is one person only (the database enforces it).
pub const ROLE_OWNER: &str = "owner";
pub const ROLE_ADMIN: &str = "admin";
pub const ROLE_CONTRIBUTOR: &str = "contributor";

/// Staff = owner or admin: they may enter the admin pages.
pub fn is_staff(role: &str) -> bool {
    role == ROLE_OWNER || role == ROLE_ADMIN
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

pub async fn create_user(
    db: &DatabaseConnection,
    email: String,
    password_hash: String,
    role: &str,
) -> Result<users::Model> {
    let model = users::ActiveModel {
        email: Set(email),
        password_hash: Set(password_hash),
        role: Set(role.to_string()),
        ..Default::default()
    };

    Ok(model.insert(db).await?)
}

/// Deletes a user (their sessions go away too, by the cascade).
pub async fn delete_user(db: &DatabaseConnection, id: i32) -> Result<u64> {
    let result = users::Entity::delete_by_id(id).exec(db).await?;

    Ok(result.rows_affected)
}

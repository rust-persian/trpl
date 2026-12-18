use anyhow::Context;
use sea_orm::DatabaseConnection;

use crate::{
    auth::{self, MAX_PASSWORD_LEN, MIN_PASSWORD_LEN},
    queries,
};

/// When there are no users yet, creates the first admin from
/// `ADMIN_EMAIL` and `ADMIN_PASSWORD`. Afterward these variables are ignored.
pub async fn seed_admin(db: &DatabaseConnection) -> anyhow::Result<()> {
    if queries::count_users(db).await? > 0 {
        return Ok(());
    }

    let email = std::env::var("ADMIN_EMAIL")
        .context("ADMIN_EMAIL is not set (needed to create the first admin)")?
        .trim()
        .to_lowercase();
    let password = std::env::var("ADMIN_PASSWORD")
        .context("ADMIN_PASSWORD is not set (needed to create the first admin)")?;

    if !email.contains('@') {
        anyhow::bail!("ADMIN_EMAIL is not a valid email");
    }

    let length = password.chars().count();

    if length < MIN_PASSWORD_LEN {
        anyhow::bail!("ADMIN_PASSWORD must be at least {MIN_PASSWORD_LEN} characters");
    }

    if length > MAX_PASSWORD_LEN {
        anyhow::bail!("ADMIN_PASSWORD must be at most {MAX_PASSWORD_LEN} characters");
    }

    let hash = auth::hash_password(password).await?;

    queries::create_user(db, email.clone(), hash, true).await?;
    tracing::info!("created the first admin: {email}");

    Ok(())
}

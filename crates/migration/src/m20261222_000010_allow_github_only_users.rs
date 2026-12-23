use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        // A user who logs in with GitHub has no email and no password.
        db.execute_unprepared("ALTER TABLE users ALTER COLUMN email DROP NOT NULL")
            .await?;
        db.execute_unprepared("ALTER TABLE users ALTER COLUMN password_hash DROP NOT NULL")
            .await?;

        // Still, every user must be able to log in somehow:
        // with email + password, or with GitHub.
        db.execute_unprepared(
            "ALTER TABLE users ADD CONSTRAINT users_login_method_check
                CHECK ((email IS NOT NULL AND password_hash IS NOT NULL) OR github_id IS NOT NULL)",
        )
        .await?;

        // A new role: `blocked` users cannot log in.
        db.execute_unprepared("ALTER TABLE users DROP CONSTRAINT users_role_check")
            .await?;
        db.execute_unprepared(
            "ALTER TABLE users ADD CONSTRAINT users_role_check
                CHECK (role IN ('owner', 'admin', 'contributor', 'blocked'))",
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        db.execute_unprepared(
            "ALTER TABLE users DROP CONSTRAINT IF EXISTS users_login_method_check",
        )
        .await?;

        // GitHub-only users cannot exist in the old schema (no email).
        db.execute_unprepared("DELETE FROM users WHERE email IS NULL OR password_hash IS NULL")
            .await?;
        db.execute_unprepared("UPDATE users SET role = 'contributor' WHERE role = 'blocked'")
            .await?;

        db.execute_unprepared("ALTER TABLE users DROP CONSTRAINT IF EXISTS users_role_check")
            .await?;
        db.execute_unprepared(
            "ALTER TABLE users ADD CONSTRAINT users_role_check
                CHECK (role IN ('owner', 'admin', 'contributor'))",
        )
        .await?;

        db.execute_unprepared("ALTER TABLE users ALTER COLUMN email SET NOT NULL")
            .await?;
        db.execute_unprepared("ALTER TABLE users ALTER COLUMN password_hash SET NOT NULL")
            .await?;

        Ok(())
    }
}

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        db.execute_unprepared(
            "ALTER TABLE users
                ADD COLUMN role varchar NOT NULL DEFAULT 'contributor',
                ADD COLUMN github_id bigint UNIQUE,
                ADD COLUMN github_login varchar",
        )
            .await?;

        // Existing admins stay admins...
        db.execute_unprepared("UPDATE users SET role = 'admin' WHERE is_admin")
            .await?;

        // ...and the oldest one (you) becomes the one and only owner.
        db.execute_unprepared(
            "UPDATE users SET role = 'owner'
             WHERE id = (SELECT id FROM users WHERE is_admin ORDER BY id LIMIT 1)",
        )
            .await?;

        db.execute_unprepared("ALTER TABLE users DROP COLUMN is_admin")
            .await?;

        db.execute_unprepared(
            "ALTER TABLE users ADD CONSTRAINT users_role_check
                CHECK (role IN ('owner', 'admin', 'contributor'))",
        )
            .await?;

        // At most one owner, enforced by the database itself:
        // a second row with role = 'owner' is rejected.
        db.execute_unprepared(
            "CREATE UNIQUE INDEX uq_users_single_owner ON users ((true)) WHERE role = 'owner'",
        )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        db.execute_unprepared("DROP INDEX IF EXISTS uq_users_single_owner")
            .await?;
        db.execute_unprepared("ALTER TABLE users DROP CONSTRAINT IF EXISTS users_role_check")
            .await?;
        db.execute_unprepared(
            "ALTER TABLE users ADD COLUMN is_admin boolean NOT NULL DEFAULT false",
        )
            .await?;
        db.execute_unprepared("UPDATE users SET is_admin = true WHERE role IN ('owner', 'admin')")
            .await?;
        db.execute_unprepared(
            "ALTER TABLE users
                DROP COLUMN role,
                DROP COLUMN github_id,
                DROP COLUMN github_login",
        )
            .await?;

        Ok(())
    }
}

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        // A line here means: "this translation / project was deleted (or a
        // project got a new slug), so its text must leave the repository".
        // `target` is the block hash (translation) or the old slug (project).
        // The publisher fills `done_at` once the repository is up to date.
        db.execute_unprepared(
            "CREATE TABLE repo_removals (
                id serial PRIMARY KEY,
                kind varchar NOT NULL,
                target varchar NOT NULL,
                actor_id integer REFERENCES users (id) ON DELETE SET NULL,
                created_at timestamptz NOT NULL DEFAULT now(),
                done_at timestamptz,
                commit_sha varchar,
                CONSTRAINT repo_removals_kind_check
                    CHECK (kind IN ('translation', 'project'))
            )",
        )
        .await?;

        db.execute_unprepared(
            "CREATE INDEX idx_repo_removals_pending
                ON repo_removals (id) WHERE done_at IS NULL",
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS repo_removals")
            .await?;

        Ok(())
    }
}

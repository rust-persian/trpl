use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        // A suggested translation of one block. The live translation stays
        // in `translations` (one row per block); a suggestion only becomes
        // live when a reviewer approves it.
        db.execute_unprepared(
            "CREATE TABLE translation_suggestions (
                id serial PRIMARY KEY,
                block_hash varchar NOT NULL,
                body text NOT NULL,
                author_id integer REFERENCES users (id) ON DELETE SET NULL,
                status varchar NOT NULL DEFAULT 'pending',
                reviewer_id integer REFERENCES users (id) ON DELETE SET NULL,
                reviewed_at timestamptz,
                review_note text,
                commit_sha varchar,
                created_at timestamptz NOT NULL DEFAULT now(),
                CONSTRAINT translation_suggestions_status_check
                    CHECK (status IN ('pending', 'approved', 'rejected'))
            )",
        )
            .await?;

        db.execute_unprepared(
            "CREATE INDEX idx_translation_suggestions_status
                ON translation_suggestions (status, created_at)",
        )
            .await?;

        // One person can have only one pending suggestion per block.
        db.execute_unprepared(
            "CREATE UNIQUE INDEX uq_translation_suggestions_one_pending
                ON translation_suggestions (author_id, block_hash)
                WHERE status = 'pending'",
        )
            .await?;

        // A suggested edit of an existing project (the slug never changes).
        db.execute_unprepared(
            "CREATE TABLE project_suggestions (
                id serial PRIMARY KEY,
                project_id integer NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
                title varchar NOT NULL,
                summary text NOT NULL,
                difficulty varchar NOT NULL,
                prerequisites text NOT NULL,
                body text NOT NULL,
                crates text NOT NULL DEFAULT '',
                author_id integer REFERENCES users (id) ON DELETE SET NULL,
                status varchar NOT NULL DEFAULT 'pending',
                reviewer_id integer REFERENCES users (id) ON DELETE SET NULL,
                reviewed_at timestamptz,
                review_note text,
                commit_sha varchar,
                created_at timestamptz NOT NULL DEFAULT now(),
                CONSTRAINT project_suggestions_status_check
                    CHECK (status IN ('pending', 'approved', 'rejected'))
            )",
        )
            .await?;

        db.execute_unprepared(
            "CREATE INDEX idx_project_suggestions_status
                ON project_suggestions (status, created_at)",
        )
            .await?;

        db.execute_unprepared(
            "CREATE UNIQUE INDEX uq_project_suggestions_one_pending
                ON project_suggestions (author_id, project_id)
                WHERE status = 'pending'",
        )
            .await?;

        // Who did what, and when: approvals, rejections, role changes.
        db.execute_unprepared(
            "CREATE TABLE audit_log (
                id serial PRIMARY KEY,
                actor_id integer REFERENCES users (id) ON DELETE SET NULL,
                action varchar NOT NULL,
                target_type varchar NOT NULL,
                target_id varchar NOT NULL,
                detail text NOT NULL DEFAULT '',
                created_at timestamptz NOT NULL DEFAULT now()
            )",
        )
            .await?;

        db.execute_unprepared("CREATE INDEX idx_audit_log_created_at ON audit_log (created_at)")
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        db.execute_unprepared("DROP TABLE IF EXISTS audit_log").await?;
        db.execute_unprepared("DROP TABLE IF EXISTS project_suggestions")
            .await?;
        db.execute_unprepared("DROP TABLE IF EXISTS translation_suggestions")
            .await?;

        Ok(())
    }
}

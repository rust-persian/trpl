use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        // When a reviewer changes the text before approving it, the text the
        // contributor wrote is kept here. NULL means: not changed by the reviewer.
        db.execute_unprepared("ALTER TABLE translation_suggestions ADD COLUMN original_body text")
            .await?;
        db.execute_unprepared("ALTER TABLE project_suggestions ADD COLUMN original_body text")
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        db.execute_unprepared("ALTER TABLE project_suggestions DROP COLUMN original_body")
            .await?;
        db.execute_unprepared("ALTER TABLE translation_suggestions DROP COLUMN original_body")
            .await?;

        Ok(())
    }
}

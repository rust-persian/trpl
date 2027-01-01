use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        // `false` is a draft: only staff see it, and it never goes to the repository.
        db.execute_unprepared(
            "ALTER TABLE projects ADD COLUMN published boolean NOT NULL DEFAULT false",
        )
        .await?;

        // The projects that exist now are already public: they stay public.
        db.execute_unprepared("UPDATE projects SET published = true")
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("ALTER TABLE projects DROP COLUMN published")
            .await?;

        Ok(())
    }
}

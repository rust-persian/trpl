use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_versions(manager).await?;
        create_chapters(manager).await?;
        create_blocks(manager).await?;
        create_translations(manager).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table("translations").to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table("blocks").to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table("chapters").to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table("versions").to_owned())
            .await
    }
}

async fn create_versions(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_table(
            Table::create()
                .table("versions")
                .col(pk_auto("id"))
                .col(string_uniq("commit_sha"))
                .col(timestamp_with_time_zone("imported_at").default(Expr::current_timestamp()))
                .to_owned(),
        )
        .await
}

async fn create_chapters(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_table(
            Table::create()
                .table("chapters")
                .col(pk_auto("id"))
                .col(integer("version_id"))
                .col(string("file_name"))
                .col(integer("position"))
                .col(text("link_definitions"))
                .foreign_key(
                    ForeignKey::create()
                        .name("fk_chapters_version")
                        .from("chapters", "version_id")
                        .to("versions", "id")
                        .on_delete(ForeignKeyAction::Cascade),
                )
                .index(
                    Index::create()
                        .name("uq_chapters")
                        .col("version_id")
                        .col("file_name")
                        .unique(),
                )
                .to_owned(),
        )
        .await
}

async fn create_blocks(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_table(
            Table::create()
                .table("blocks")
                .col(pk_auto("id"))
                .col(integer("chapter_id"))
                .col(string("kind"))
                .col(integer("position"))
                .col(text("source"))
                .col(string("hash"))
                .foreign_key(
                    ForeignKey::create()
                        .name("fk_blocks_chapter")
                        .from("blocks", "chapter_id")
                        .to("chapters", "id")
                        .on_delete(ForeignKeyAction::Cascade),
                )
                .index(
                    Index::create()
                        .name("uq_blocks")
                        .col("chapter_id")
                        .col("position")
                        .unique(),
                )
                .to_owned(),
        )
        .await
}

async fn create_translations(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    manager
        .create_table(
            Table::create()
                .table("translations")
                .col(string("hash").primary_key())
                .col(text("body"))
                .col(timestamp_with_time_zone("updated_at").default(Expr::current_timestamp()))
                .to_owned(),
        )
        .await
}

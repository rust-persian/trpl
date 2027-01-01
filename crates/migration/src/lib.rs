pub use sea_orm_migration::prelude::*;

mod m20261214_000001_create_tables;
mod m20261217_000002_add_blocks_hash_index;
mod m20261217_000003_add_versions_committed_at;
mod m20261217_000004_add_translations_status;
mod m20261217_000005_create_users_and_sessions;
mod m20261220_000006_create_projects;
mod m20261220_000007_add_projects_crates;
mod m20261222_000008_add_roles_and_github_identity;
mod m20261222_000009_create_suggestions_and_audit_log;
mod m20261222_000010_allow_github_only_users;
mod m20261224_000011_add_original_body;
mod m20261224_000012_create_repo_removals;
mod m20270101_000013_add_projects_published;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261214_000001_create_tables::Migration),
            Box::new(m20261217_000002_add_blocks_hash_index::Migration),
            Box::new(m20261217_000003_add_versions_committed_at::Migration),
            Box::new(m20261217_000004_add_translations_status::Migration),
            Box::new(m20261217_000005_create_users_and_sessions::Migration),
            Box::new(m20261220_000006_create_projects::Migration),
            Box::new(m20261220_000007_add_projects_crates::Migration),
            Box::new(m20261222_000008_add_roles_and_github_identity::Migration),
            Box::new(m20261222_000009_create_suggestions_and_audit_log::Migration),
            Box::new(m20261222_000010_allow_github_only_users::Migration),
            Box::new(m20261224_000011_add_original_body::Migration),
            Box::new(m20261224_000012_create_repo_removals::Migration),
            Box::new(m20270101_000013_add_projects_published::Migration),
        ]
    }
}

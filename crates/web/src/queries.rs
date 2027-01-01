//! All database queries, grouped by topic:
//! - `book`: versions, chapters, blocks and progress,
//! - `contributors`: who worked on the book and on the projects,
//! - `translations`: create, edit, review and delete translations,
//! - `drafts`: old-version drafts and the review list,
//! - `orphans`: translations whose block is gone,
//! - `projects`: the project cards and their texts,
//! - `removals`: deletions that must also leave the repository,
//! - `search`: all texts, for the search index,
//! - `users`: the admin users.

mod audit;
mod book;
mod contributors;
mod drafts;
mod orphans;
mod project_suggestions;
mod projects;
mod removals;
mod search;
mod suggestions;
mod translations;
mod users;

pub const STATUS_DRAFT: &str = "draft";
pub const STATUS_REVIEWED: &str = "reviewed";

pub use audit::{log_action, recent_audit};
pub use book::{
    block_by_hash, blocks_by_hashes, blocks_of, chapters_of, first_headings, latest_version,
    translation_counts,
};
pub use contributors::{is_github_user, project_contributors, translation_contributors};
pub use drafts::{count_drafts, draft_page, find_draft};
pub use orphans::{Orphan, orphan_translations};
pub use project_suggestions::{
    apply_project_suggestion, count_pending_project_suggestions,
    count_pending_project_suggestions_of, edit_project_suggestion, lock_project_suggestion,
    pending_project_suggestion_of, pending_project_suggestions, project_suggestions_of,
    record_direct_project, review_project_suggestion, save_project_suggestion,
    withdraw_project_suggestion,
};
pub use projects::{
    DIFFICULTIES, ProjectInput, create_project, difficulty_rank, list_projects,
    list_published_projects, project_by_id, project_by_slug, set_project_published, update_project,
};
pub use removals::{
    REMOVAL_PROJECT, delete_project_as_staff, delete_translation_as_staff,
    delete_translations_as_staff, record_removal,
};
pub use search::{all_blocks_of, all_translations};
pub use suggestions::{
    SUGGESTION_APPROVED, SUGGESTION_PENDING, SUGGESTION_REJECTED, apply_translation, count_pending,
    count_pending_of, edit_suggestion, lock_suggestion, pending_hashes_of, pending_suggestion_of,
    pending_suggestions, review_suggestion, save_suggestion, set_status_as_staff, suggestions_of,
    withdraw_suggestion,
};
pub use translations::{
    insert_translation, set_translation_status, translation_by_hash, translations_for,
    update_translation,
};
pub use users::{
    ROLE_ADMIN, ROLE_BLOCKED, ROLE_CONTRIBUTOR, ROLE_OWNER, count_users, create_user, delete_user,
    display_name, is_staff, list_users, set_user_role, sign_in_github_user, user_by_email,
    user_by_id,
};

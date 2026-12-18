//! All database queries, grouped by topic:
//! - `book`: versions, chapters, blocks and progress,
//! - `translations`: create, edit, review and delete translations,
//! - `drafts`: old-version drafts and the review list,
//! - `orphans`: translations whose block is gone,
//! - `users`: the admin users.

mod book;
mod drafts;
mod orphans;
mod translations;
mod users;

pub const STATUS_DRAFT: &str = "draft";
pub const STATUS_REVIEWED: &str = "reviewed";

pub use book::{block_by_hash, blocks_of, chapters_of, first_headings, latest_version, progress};
pub use drafts::{draft_translations, find_draft};
pub use orphans::{Orphan, orphan_translations};
pub use translations::{
    delete_translation, delete_translations, insert_translation, set_translation_status,
    translation_by_hash, translations_for, update_translation,
};
pub use users::{count_users, create_user, delete_user, list_users, user_by_email};

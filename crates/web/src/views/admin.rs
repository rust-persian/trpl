//! The admin panel pages. Each page has its own file in `admin/`.

mod dashboard;
mod draft_list;
mod orphan_list;
mod project_suggestion_list;
mod suggestion_list;
mod user_list;

pub use dashboard::admin_dashboard;
pub use draft_list::{DraftList, DraftRow, drafts};
pub use orphan_list::orphans;
pub use project_suggestion_list::{
    DiffKind, DiffLine, FieldDiff, ProjectSuggestionRow, review_project_suggestions,
};
pub use suggestion_list::{SuggestionRow, review_suggestions};
pub use user_list::{AuditRow, UserRow, users};

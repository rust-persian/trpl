//! The HTML pages (maud). Every group of pages has its own file:
//! - `layout`: the frame around every page,
//! - `icons`: the SVG icons,
//! - `reader`: the index and the chapter pages,
//! - `projects`: the project cards, the project page and its admin form,
//! - `contributors`: the chips of the people who helped,
//! - `translate`: the translation form,
//! - `login_page`: the login form,
//! - `admin`: the admin panel (with its own folder).

mod account;
mod admin;
mod contributors;
mod icons;
mod layout;
mod login_page;
mod projects;
mod reader;
mod translate;

pub use account::{MyProjectSuggestionRow, MySuggestionRow, my_suggestions};
pub use admin::{
    AuditRow, DiffKind, DiffLine, DraftRow, FieldDiff, ProjectSuggestionRow, SuggestionRow,
    UserRow, admin_dashboard, drafts, orphans, review_project_suggestions, review_suggestions,
    users,
};
pub use contributors::Contributor;
pub use layout::Viewer;
pub use login_page::{emergency_login, login};
pub use projects::{
    AdminProjectRow, ChapterOption, CrateInfo, PrereqLink, ProjectCard, ProjectFormData,
    ProjectPage, admin_projects, project_form, project_page, projects_index, suggest_project_form,
};
pub use reader::{IndexItem, NavLink, RenderedBlock, chapter, index};
pub use translate::{DraftNote, FormMode, back_with_anchor, translate_form};

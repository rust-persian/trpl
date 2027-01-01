//! The HTML pages (maud). Every group of pages has its own file:
//! - `layout`: the frame around every page,
//! - `assets`: versioned addresses of CSS and JavaScript,
//! - `icons`: the SVG icons,
//! - `error_page`: the pages for 404 and the other errors,
//! - `reader`: the index and the chapter pages,
//! - `projects`: the project cards, the project page and its admin form,
//! - `search`: the search form and its results,
//! - `contributors`: the chips of the people who helped,
//! - `seo`: the `<head>` tags for search engines,
//! - `translate`: the translation form,
//! - `login_page`: the login form,
//! - `admin`: the admin panel (with its own folder).

mod account;
mod admin;
mod assets;
mod contributors;
mod error_page;
mod icons;
mod layout;
mod login_page;
mod markers;
mod outline;
mod projects;
mod reader;
mod search;
mod seo;
mod translate;

pub use account::{MyProjectSuggestionRow, MySuggestionRow, my_suggestions};
pub use admin::{
    AuditRow, DiffKind, DiffLine, DraftList, DraftRow, FieldDiff, ProjectSuggestionRow,
    SuggestionRow, UserRow, admin_dashboard, drafts, orphans, review_project_suggestions,
    review_suggestions, users,
};
pub use assets::{is_current_asset, is_current_stylesheet, stylesheet_body};
pub use contributors::Contributor;
pub use error_page::{Denial, error_page};
pub use layout::Viewer;
pub use login_page::{emergency_login, login};
pub use markers::{has_label, marker_classes};
pub use outline::OutlineItem;
pub use projects::{
    AdminProjectRow, ChapterOption, CrateInfo, PrereqLink, ProjectCard, ProjectFormData,
    ProjectPage, admin_projects, page_label, preview_pager, project_form, project_page,
    project_page_href, projects_index, suggest_project_form,
};
pub use reader::{IndexItem, ItemProgress, NavLink, RenderedBlock, chapter, index};
pub use search::{SearchHit, SearchScope, search_results};
pub use seo::{SITE_NAME, Seo, absolute_url, description_from_html, init_site_url, site_url};
pub use translate::{DraftNote, FormMode, back_with_anchor, translate_form};

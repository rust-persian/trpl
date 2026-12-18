//! The HTML pages (maud). Every group of pages has its own file:
//! - `layout`: the frame around every page,
//! - `icons`: the SVG icons,
//! - `reader`: the index and the chapter pages,
//! - `translate`: the translation form,
//! - `login_page`: the login form,
//! - `admin`: the admin panel (with its own folder).

mod admin;
mod icons;
mod layout;
mod login_page;
mod reader;
mod translate;

pub use admin::{DraftRow, UserRow, admin_dashboard, drafts, orphans, users};
pub use login_page::login;
pub use reader::{IndexItem, NavLink, RenderedBlock, chapter, index};
pub use translate::{DraftNote, FormMode, back_with_anchor, translate_form};

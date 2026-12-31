//! Everything about who is logged in:
//! - `password`: hashing and checking passwords,
//! - `GitHub`: login with GitHub (OAuth),
//! - `session`: tokens, cookies and "who is this request?",
//! - `middleware`: the guard of the admin routes,
//! - `throttle`: the limit on failed logins.

mod github;
mod middleware;
mod password;
mod session;
mod throttle;

pub use github::{
    authorize_url, clear_state_cookie, fetch_identity, new_state, state_cookie, state_from_cookie,
};
pub use middleware::{CurrentUser, forbidden, require_admin, require_member, require_owner};
pub use password::{dummy_hash, hash_password, verify_password, warm_up};
pub use session::{
    clear_cookie, create_session, current_member, current_user, destroy_session, session_cookie,
};
pub use throttle::LoginLimiter;

/// Not under `/admin`: contributors log in here too.
pub const LOGIN_PATH: &str = "/login";
pub const LOGOUT_PATH: &str = "/logout";

pub const MIN_PASSWORD_LEN: usize = 12;

/// Argon2 is slow on purpose; a huge password would only waste CPU.
pub const MAX_PASSWORD_LEN: usize = 1024;

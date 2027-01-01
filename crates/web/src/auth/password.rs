use std::sync::LazyLock;

use anyhow::Context;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use tokio::sync::Semaphore;

/// One Argon2 run needs about 19 MiB and a whole CPU core. Without a limit,
/// many login requests at once could use all the memory of the server.
static SLOTS: Semaphore = Semaphore::const_new(2);

fn hash_blocking(password: &str) -> anyhow::Result<String> {
    // `hash_password` generates a random salt by itself.
    let hash = Argon2::default()
        .hash_password(password.as_bytes())
        .map_err(|e| anyhow::anyhow!("failed to hash password: {e}"))?;

    Ok(hash.to_string())
}

fn verify_blocking(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
        .unwrap_or(false)
}

/// Argon2 uses the CPU for a long time. Running it directly inside an
/// async handler would block the whole runtime thread, so it runs on
/// a blocking thread.
pub async fn hash_password(password: String) -> anyhow::Result<String> {
    let slot = SLOTS
        .acquire()
        .await
        .context("the password slots are closed")?;

    tokio::task::spawn_blocking(move || {
        let _slot = slot;

        hash_blocking(&password)
    })
    .await
    .context("the password hashing task failed")?
}

pub async fn verify_password(password: String, hash: String) -> bool {
    let Ok(slot) = SLOTS.acquire().await else {
        return false;
    };

    tokio::task::spawn_blocking(move || {
        let _slot = slot;

        verify_blocking(&password, &hash)
    })
    .await
    .unwrap_or(false)
}

static DUMMY_HASH: LazyLock<String> =
    LazyLock::new(|| hash_blocking("dummy-password-for-timing").unwrap_or_default());

/// A valid hash of a password nobody knows. The login handler verifies
/// against it when the email does not exist, so that "unknown email" and
/// "wrong password" take the same time.
pub fn dummy_hash() -> &'static str {
    DUMMY_HASH.as_str()
}

/// Computes the dummy hash at startup. Otherwise, the first login with an
/// unknown email would be slower than the others, and that is measurable.
pub async fn warm_up() {
    let _ = tokio::task::spawn_blocking(|| dummy_hash().len()).await;
}

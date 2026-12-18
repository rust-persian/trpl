use std::time::Duration;

use moka::future::Cache;

/// After this many failures the email is blocked for a while.
const MAX_FAILURES: u32 = 10;

/// Every new failure restarts this window.
const WINDOW: Duration = Duration::from_secs(15 * 60);

/// Counts failed logins per email, in memory.
/// The counters disappear by themselves after `WINDOW`.
#[derive(Clone)]
pub struct LoginLimiter {
    failures: Cache<String, u32>,
}

impl LoginLimiter {
    pub fn new() -> Self {
        let failures = Cache::builder()
            .max_capacity(10_000)
            .time_to_live(WINDOW)
            .build();

        Self { failures }
    }

    pub async fn is_blocked(&self, key: &str) -> bool {
        self.failures
            .get(key)
            .await
            .is_some_and(|count| count >= MAX_FAILURES)
    }

    pub async fn record_failure(&self, key: &str) {
        let count = self.failures.get(key).await.unwrap_or(0);

        self.failures.insert(key.to_string(), count + 1).await;
    }

    pub async fn reset(&self, key: &str) {
        self.failures.invalidate(key).await;
    }
}

impl Default for LoginLimiter {
    fn default() -> Self {
        Self::new()
    }
}

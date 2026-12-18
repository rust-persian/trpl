use anyhow::Context;

/// Settings read from the environment (and `.env` in development).
pub struct Config {
    pub database_url: String,
    pub cookie_secure: bool,
    pub bind_addr: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
        let cookie_secure = std::env::var("COOKIE_SECURE").is_ok_and(|v| v == "true" || v == "1");
        let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());

        Ok(Self {
            database_url,
            cookie_secure,
            bind_addr,
        })
    }
}

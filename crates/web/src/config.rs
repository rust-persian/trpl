use anyhow::Context;

/// Settings for "Login with GitHub". `None` in `Config` means the feature is off.
#[derive(Clone)]
pub struct GithubConfig {
    pub client_id: String,
    pub client_secret: String,
    /// The callback address that is registered in the GitHub OAuth App.
    pub redirect_uri: String,
    /// The numeric GitHub id of the owner. When this GitHub account logs in
    /// for the first time, it is attached to the existing owner row.
    pub owner_id: Option<i64>,
}

/// Settings read from the environment (and `.env` in development).
pub struct Config {
    pub database_url: String,
    pub cookie_secure: bool,
    pub bind_addr: String,
    /// The public address of the site (`PUBLIC_URL`), used for SEO.
    pub site_url: Option<String>,
    pub github: Option<GithubConfig>,
    /// The emergency login of the owner (email + password). Off by default.
    pub password_login: bool,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
        let cookie_secure = std::env::var("COOKIE_SECURE").is_ok_and(|v| v == "true" || v == "1");
        let password_login =
            std::env::var("ALLOW_PASSWORD_LOGIN").is_ok_and(|v| v == "true" || v == "1");
        let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());

        let site_url = std::env::var("PUBLIC_URL")
            .ok()
            .map(|value| value.trim().trim_end_matches('/').to_string())
            .filter(|value| !value.is_empty());

        // An empty value counts as "not set".
        let client_id = std::env::var("GITHUB_CLIENT_ID")
            .ok()
            .filter(|value| !value.trim().is_empty());

        let github = match client_id {
            None => None,
            Some(client_id) => {
                let client_secret = std::env::var("GITHUB_CLIENT_SECRET").context(
                    "GITHUB_CLIENT_SECRET is not set (it is needed together with GITHUB_CLIENT_ID)",
                )?;
                let public_url = std::env::var("PUBLIC_URL")
                    .context("PUBLIC_URL is not set (it is needed for GitHub login)")?;
                let owner_id = std::env::var("OWNER_GITHUB_ID")
                    .ok()
                    .filter(|value| !value.trim().is_empty())
                    .map(|value| value.trim().parse::<i64>())
                    .transpose()
                    .context("OWNER_GITHUB_ID must be a number")?;

                Some(GithubConfig {
                    client_id,
                    client_secret,
                    redirect_uri: format!(
                        "{}/auth/github/callback",
                        public_url.trim().trim_end_matches('/')
                    ),
                    owner_id,
                })
            }
        };

        Ok(Self {
            database_url,
            cookie_secure,
            bind_addr,
            site_url,
            github,
            password_login,
        })
    }
}

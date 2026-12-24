//! The small part of the GitHub API that the publisher needs.
//!
//! The publisher signs in as a GitHub App: the private key makes a JWT that
//! lives a few minutes, and GitHub trades it for an installation token that
//! lives one hour and works only for this repository.

use anyhow::{Context, Result, bail};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use reqwest::{Client, Method, RequestBuilder, Response, StatusCode};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const API: &str = "https://api.github.com";
const API_VERSION: &str = "2022-11-28";

pub struct Config {
    app_id: String,
    installation_id: String,
    key_pem: Vec<u8>,
    repo: String,
    branch: String,
}

fn env(name: &str) -> Result<String> {
    std::env::var(name).with_context(|| format!("{name} is not set (see .env.example)"))
}

/// `~/x` means "x in the home directory"; the shell does not do this for
/// values that come from a `.env` file.
fn expand_home(path: &str) -> String {
    match (path.strip_prefix("~/"), std::env::var("HOME")) {
        (Some(rest), Ok(home)) => format!("{home}/{rest}"),
        _ => path.to_string(),
    }
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let key_path = expand_home(&env("GITHUB_APP_KEY_PATH")?);
        let key_pem = std::fs::read(&key_path)
            .with_context(|| format!("cannot read the private key at {key_path}"))?;

        Ok(Self {
            app_id: env("GITHUB_APP_ID")?,
            installation_id: env("GITHUB_APP_INSTALLATION_ID")?,
            key_pem,
            repo: env("GITHUB_REPO")?,
            branch: std::env::var("GITHUB_BRANCH").unwrap_or_else(|_| "main".to_string()),
        })
    }
}

/// Someone who appears as author or committer of a commit.
pub struct Person {
    pub name: String,
    pub email: String,
    /// like 2026-12-23T10:00:00Z
    pub date: String,
}

impl Person {
    fn to_json(&self) -> Value {
        json!({ "name": self.name, "email": self.email, "date": self.date })
    }
}

/// The newest commit of the branch and its tree.
pub struct Head {
    pub commit: String,
    pub tree: String,
}

pub fn now() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

pub struct GitHub {
    http: Client,
    token: String,
    repo: String,
    branch: String,
    bot_name: String,
    bot_email: String,
}

#[derive(Serialize)]
struct Claims {
    iat: u64,
    exp: u64,
    iss: String,
}

fn make_jwt(config: &Config) -> Result<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();

    let claims = Claims {
        // a minute back, in case the clock of this computer is a bit fast
        iat: now.saturating_sub(60),
        exp: now + 9 * 60,
        iss: config.app_id.clone(),
    };

    let key = EncodingKey::from_rsa_pem(&config.key_pem)
        .context("the private key is not a valid RSA .pem file")?;

    Ok(encode(&Header::new(Algorithm::RS256), &claims, &key)?)
}

fn with_headers(request: RequestBuilder) -> RequestBuilder {
    request
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", API_VERSION)
}

async fn ok(response: Response) -> Result<Response> {
    let status = response.status();

    if status.is_success() {
        return Ok(response);
    }

    let text = response.text().await.unwrap_or_default();

    bail!("GitHub answered {status}: {text}")
}

async fn json_of(request: RequestBuilder) -> Result<Value> {
    let response = ok(with_headers(request).send().await?).await?;

    Ok(response.json().await?)
}

fn text_of(value: &Value, key: &str) -> Result<String> {
    value[key]
        .as_str()
        .map(str::to_string)
        .with_context(|| format!("the answer of GitHub has no `{key}`"))
}

impl GitHub {
    pub async fn connect(config: Config) -> Result<Self> {
        let repo_name = config
            .repo
            .split_once('/')
            .map(|(_, name)| name.to_string())
            .context("GITHUB_REPO must look like owner/name")?;

        let http = Client::builder()
            .user_agent("trpl-publisher")
            .timeout(Duration::from_secs(60))
            .build()?;

        let jwt = make_jwt(&config)?;

        // The token may only touch this repository, and only its contents.
        let reply = json_of(
            http.post(format!(
                "{API}/app/installations/{}/access_tokens",
                config.installation_id
            ))
            .bearer_auth(&jwt)
            .json(&json!({
                "repositories": [repo_name],
                "permissions": { "contents": "write" },
            })),
        )
        .await?;
        let token = text_of(&reply, "token")?;

        // The bot is the committer. Its noreply email needs its numeric id.
        let app = json_of(http.get(format!("{API}/app")).bearer_auth(&jwt)).await?;
        let slug = text_of(&app, "slug")?;

        let bot = json_of(
            http.get(format!("{API}/users/{slug}%5Bbot%5D"))
                .bearer_auth(&token),
        )
        .await?;
        let bot_id = bot["id"]
            .as_i64()
            .context("the answer of GitHub has no bot id")?;

        Ok(Self {
            http,
            token,
            repo: config.repo,
            branch: config.branch,
            bot_name: format!("{slug}[bot]"),
            bot_email: format!("{bot_id}+{slug}[bot]@users.noreply.github.com"),
        })
    }

    fn call(&self, method: Method, path: &str) -> RequestBuilder {
        self.http
            .request(method, format!("{API}/repos/{}/{path}", self.repo))
            .bearer_auth(&self.token)
    }

    async fn get(&self, path: &str) -> Result<Value> {
        json_of(self.call(Method::GET, path)).await
    }

    async fn post(&self, path: &str, body: Value) -> Result<Value> {
        json_of(self.call(Method::POST, path).json(&body)).await
    }

    pub async fn head(&self) -> Result<Head> {
        let reference = self.get(&format!("git/ref/heads/{}", self.branch)).await?;
        let commit = text_of(&reference["object"], "sha")?;

        let details = self.get(&format!("git/commits/{commit}")).await?;
        let tree = text_of(&details["tree"], "sha")?;

        Ok(Head { commit, tree })
    }

    /// The text of a file at a commit; `None` when the file does not exist.
    pub async fn read_file(&self, path: &str, reference: &str) -> Result<Option<String>> {
        let response = self
            .call(Method::GET, &format!("contents/{path}?ref={reference}"))
            .header("Accept", "application/vnd.github.raw+json")
            .header("X-GitHub-Api-Version", API_VERSION)
            .send()
            .await?;

        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }

        Ok(Some(ok(response).await?.text().await?))
    }

    /// True when a file or a folder exists at a commit.
    pub async fn exists(&self, path: &str, reference: &str) -> Result<bool> {
        let response =
            with_headers(self.call(Method::GET, &format!("contents/{path}?ref={reference}")))
                .send()
                .await?;

        if response.status() == StatusCode::NOT_FOUND {
            return Ok(false);
        }

        ok(response).await?;

        Ok(true)
    }

    /// The person for the commits that the bot writes itself.
    pub fn bot(&self) -> Person {
        Person {
            name: self.bot_name.clone(),
            email: self.bot_email.clone(),
            date: now(),
        }
    }

    /// All the files (not folders) under `prefix` at a tree.
    pub async fn list_paths(&self, prefix: &str, tree: &str) -> Result<Vec<String>> {
        let reply = self.get(&format!("git/trees/{tree}?recursive=1")).await?;

        if reply["truncated"].as_bool().unwrap_or(false) {
            bail!("the repository is too big to be listed in one answer");
        }

        Ok(reply["tree"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|entry| entry["type"].as_str() == Some("blob"))
            .filter_map(|entry| entry["path"].as_str())
            .filter(|path| path.starts_with(prefix))
            .map(str::to_string)
            .collect())
    }

    /// The suggestions that are already in the last 100 commits:
    /// `Suggestion-Id` -> commit. It protects against a double commit when
    /// the publisher stopped before it could save the commit in the database.
    pub async fn published(&self) -> Result<HashMap<String, String>> {
        let list = self
            .get(&format!("commits?sha={}&per_page=100", self.branch))
            .await?;

        let mut found = HashMap::new();

        for commit in list.as_array().into_iter().flatten() {
            let (Some(sha), Some(message)) =
                (commit["sha"].as_str(), commit["commit"]["message"].as_str())
            else {
                continue;
            };

            for line in message.lines() {
                if let Some(id) = line.strip_prefix("Suggestion-Id: ") {
                    found.insert(id.trim().to_string(), sha.to_string());
                }
            }
        }

        Ok(found)
    }

    /// One commit on top of `parent` that writes `files`.
    /// Fails (and changes nothing) if somebody pushed in the meantime.
    pub async fn commit(
        &self,
        parent: &Head,
        files: &[(String, String)],
        message: &str,
        author: &Person,
    ) -> Result<Head> {
        self.commit_changes(parent, files, &[], message, author)
            .await
    }

    /// Like `commit`, and it also deletes the files in `deletions`.
    pub async fn commit_changes(
        &self,
        parent: &Head,
        files: &[(String, String)],
        deletions: &[String],
        message: &str,
        author: &Person,
    ) -> Result<Head> {
        let tree = if files.is_empty() && deletions.is_empty() {
            parent.tree.clone()
        } else {
            let mut entries: Vec<Value> = files
                .iter()
                .map(|(path, content)| {
                    json!({ "path": path, "mode": "100644", "type": "blob", "content": content })
                })
                .collect();

            // `"sha": null` removes the file from the new tree.
            entries.extend(deletions.iter().map(
                |path| json!({ "path": path, "mode": "100644", "type": "blob", "sha": null }),
            ));

            let created = self
                .post(
                    "git/trees",
                    json!({ "base_tree": parent.tree, "tree": entries }),
                )
                .await?;

            text_of(&created, "sha")?
        };

        let committer = Person {
            name: self.bot_name.clone(),
            email: self.bot_email.clone(),
            date: now(),
        };

        let created = self
            .post(
                "git/commits",
                json!({
                    "message": message,
                    "tree": tree,
                    "parents": [parent.commit],
                    "author": author.to_json(),
                    "committer": committer.to_json(),
                }),
            )
            .await?;
        let commit = text_of(&created, "sha")?;

        // `force: false`: the branch may only move forward.
        json_of(
            self.call(Method::PATCH, &format!("git/refs/heads/{}", self.branch))
                .json(&json!({ "sha": commit, "force": false })),
        )
        .await?;

        Ok(Head { commit, tree })
    }
}

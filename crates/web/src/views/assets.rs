//! Versioned addresses of the CSS, JavaScript and icon files, such as
//! `/static/css/app.css?v=3f9a1c0b2d4e`.
//!
//! The version is a hash of the file. A changed file gets a new address, so
//! the browser may keep every address for a year without asking again.

use std::{collections::HashMap, fs, sync::LazyLock};

use axum::body::Bytes;
use sha2::{Digest, Sha256};

/// The CSS files of every page. The order matters: a later rule wins.
const STYLES: [&str; 14] = [
    "static/css/app.css",
    "static/css/prose.css",
    "static/css/highlight.css",
    "static/css/admin.css",
    "static/css/extras.css",
    "static/css/translate.css",
    "static/css/projects.css",
    "static/css/editor.css",
    "static/css/pager.css",
    "static/css/errors.css",
    "static/css/outline.css",
    "static/css/header.css",
    "static/css/footer.css",
    "static/css/search.css",
];

/// All of `STYLES` in one piece: the browser asks once instead of many times.
struct Stylesheet {
    body: Bytes,
    version: String,
}

static STYLESHEET: LazyLock<Stylesheet> = LazyLock::new(build_stylesheet);

fn build_stylesheet() -> Stylesheet {
    let mut css = Vec::new();

    for path in STYLES {
        match fs::read(path) {
            Ok(bytes) => {
                css.extend_from_slice(&bytes);
                css.push(b'\n');
            }
            Err(e) => tracing::warn!("cannot read {path}: {e}"),
        }
    }

    Stylesheet {
        version: fingerprint(&css),
        body: Bytes::from(css),
    }
}

/// A short hash of the content.
fn fingerprint(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .take(6)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The address of the combined CSS, for the `<head>`.
pub fn stylesheet_url() -> String {
    if cfg!(debug_assertions) {
        "/assets/site.css".to_string()
    } else {
        format!("/assets/site.css?v={}", STYLESHEET.version)
    }
}

/// The combined CSS. A debug build reads the files every time, so a change
/// is visible after a reload.
pub fn stylesheet_body() -> Bytes {
    if cfg!(debug_assertions) {
        build_stylesheet().body
    } else {
        STYLESHEET.body.clone()
    }
}

/// Like `is_current_asset`, for the combined CSS.
pub fn is_current_stylesheet(query: Option<&str>) -> bool {
    !cfg!(debug_assertions)
        && query
            .and_then(|query| query.strip_prefix("v="))
            .is_some_and(|version| version == STYLESHEET.version)
}

/// `public path -> version`. Built once, the first time it is needed.
static VERSIONS: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    let mut versions = HashMap::new();

    // Relative to the working directory, like the `ServeDir` of the router.
    for folder in ["static/css", "static/js", "static/icons"] {
        let Ok(entries) = fs::read_dir(folder) else {
            tracing::warn!("cannot read {folder}: its files are not versioned");
            continue;
        };

        for entry in entries.flatten() {
            let Ok(bytes) = fs::read(entry.path()) else {
                continue;
            };
            let name = entry.file_name().to_string_lossy().into_owned();
            versions.insert(format!("/{folder}/{name}"), fingerprint(&bytes));
        }
    }

    versions
});

/// The address to write into the HTML. In a debug build the files change
/// while the server runs, so there the address has no version.
pub fn asset(path: &str) -> String {
    match VERSIONS.get(path) {
        Some(version) if !cfg!(debug_assertions) => format!("{path}?v={version}"),
        _ => path.to_string(),
    }
}

/// Is `?v=…` the version of the file that this server has? Only then may the
/// answer be cached for a long time.
pub fn is_current_asset(path: &str, query: Option<&str>) -> bool {
    !cfg!(debug_assertions)
        && query
            .and_then(|query| query.strip_prefix("v="))
            .is_some_and(|version| VERSIONS.get(path).is_some_and(|v| v == version))
}

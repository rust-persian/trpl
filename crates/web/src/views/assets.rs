//! Versioned addresses of the CSS, JavaScript and icon files, such as
//! `/static/css/app.css?v=3f9a1c0b2d4e`.
//!
//! The version is a hash of the file. A changed file gets a new address, so
//! the browser may keep every address for a year without asking again.

use std::{collections::HashMap, fs, sync::LazyLock};

use sha2::{Digest, Sha256};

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
            let version: String = Sha256::digest(&bytes)
                .iter()
                .take(6)
                .map(|byte| format!("{byte:02x}"))
                .collect();

            versions.insert(format!("/{folder}/{name}"), version);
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

//! Files that must leave the repository: the text of a deleted translation,
//! and the file of a deleted (or renamed) project.

use crate::{
    content::{self, Files},
    github::{GitHub, Head},
};
use anyhow::Result;
use std::collections::HashSet;

const TRANSLATIONS_DIR: &str = "content/translations/";
const PROJECTS_DIR: &str = "content/projects/";

/// What one commit has to do.
#[derive(Default)]
pub struct Change {
    pub files: Files,
    pub deletions: Vec<String>,
}

impl Change {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && self.deletions.is_empty()
    }
}

/// Takes the sections `doomed` says yes to out of the chapter files.
/// A file that has no section left is deleted (the baseline does not make
/// such files either).
pub async fn translations(
    github: &GitHub,
    head: &Head,
    doomed: impl Fn(&str) -> bool,
) -> Result<Change> {
    let mut change = Change::default();

    for path in github.list_paths(TRANSLATIONS_DIR, &head.tree).await? {
        let Some(text) = github.read_file(&path, &head.commit).await? else {
            continue;
        };

        let mut sections = content::parse_translation_file(&text);
        let before = sections.len();
        sections.retain(|(hash, _)| !doomed(hash.as_str()));

        if sections.len() == before {
            continue;
        }

        if sections.is_empty() {
            change.deletions.push(path);
            continue;
        }

        let name = path.trim_start_matches(TRANSLATIONS_DIR).to_string();
        let text = content::render_translation_file(&name, &sections);
        change.files.push((path, text));
    }

    Ok(change)
}

/// The file of one project, if it is in the repository.
pub async fn project(github: &GitHub, head: &Head, slug: &str) -> Result<Change> {
    let path = content::project_path(slug)?;
    let mut change = Change::default();

    if github.exists(&path, &head.commit).await? {
        change.deletions.push(path);
    }

    Ok(change)
}

/// The project files whose slug is not in the database.
pub async fn unknown_projects(
    github: &GitHub,
    head: &Head,
    known: &HashSet<&str>,
) -> Result<Vec<String>> {
    let paths = github.list_paths(PROJECTS_DIR, &head.tree).await?;

    Ok(paths
        .into_iter()
        .filter(|path| {
            path.trim_start_matches(PROJECTS_DIR)
                .strip_suffix(".md")
                .is_some_and(|slug| !slug.contains('/') && !known.contains(slug))
        })
        .collect())
}

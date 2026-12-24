//! What the publisher reads from the database.

use anyhow::{Result, bail};
use entity::{
    blocks, chapters, project_suggestions, projects, repo_removals, translation_suggestions,
    translations, users, versions,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, Set, prelude::DateTimeWithTimeZone,
};
use std::collections::{BTreeMap, HashMap};

const APPROVED: &str = "approved";

/// An approved suggestion that is not in the repository yet.
pub enum Item {
    Translation(translation_suggestions::Model),
    Project(Box<project_suggestions::Model>),
}

impl Item {
    pub fn id(&self) -> i32 {
        match self {
            Self::Translation(m) => m.id,
            Self::Project(m) => m.id,
        }
    }

    /// The name used in the commit message (`Suggestion-Id`).
    pub fn key(&self) -> String {
        match self {
            Self::Translation(m) => format!("translation-{}", m.id),
            Self::Project(m) => format!("project-{}", m.id),
        }
    }

    pub fn author_id(&self) -> Option<i32> {
        match self {
            Self::Translation(m) => m.author_id,
            Self::Project(m) => m.author_id,
        }
    }

    pub fn reviewer_id(&self) -> Option<i32> {
        match self {
            Self::Translation(m) => m.reviewer_id,
            Self::Project(m) => m.reviewer_id,
        }
    }

    /// A staff member who saved or reviewed their own work: author and
    /// reviewer are the same person.
    pub fn is_direct(&self) -> bool {
        self.author_id().is_some() && self.author_id() == self.reviewer_id()
    }

    /// The reviewer changed the text before approving it.
    pub fn edited_by_reviewer(&self) -> bool {
        match self {
            Self::Translation(m) => m.original_body.is_some(),
            Self::Project(m) => m.original_body.is_some(),
        }
    }

    /// When the reviewer decided; this is the date of the commit.
    pub fn decided_at(&self) -> DateTimeWithTimeZone {
        match self {
            Self::Translation(m) => m.reviewed_at.unwrap_or(m.created_at),
            Self::Project(m) => m.reviewed_at.unwrap_or(m.created_at),
        }
    }
}

/// Approved suggestions without a commit, oldest decision first.
pub async fn load_queue(db: &DatabaseConnection) -> Result<Vec<Item>> {
    let mut items: Vec<Item> = Vec::new();

    let translations = translation_suggestions::Entity::find()
        .filter(translation_suggestions::Column::Status.eq(APPROVED))
        .filter(translation_suggestions::Column::CommitSha.is_null())
        .all(db)
        .await?;
    items.extend(translations.into_iter().map(Item::Translation));

    let projects = project_suggestions::Entity::find()
        .filter(project_suggestions::Column::Status.eq(APPROVED))
        .filter(project_suggestions::Column::CommitSha.is_null())
        .all(db)
        .await?;
    items.extend(projects.into_iter().map(|m| Item::Project(Box::new(m))));

    items.sort_by_key(|item| (item.decided_at(), item.id()));

    Ok(items)
}

/// Saves the commit in the row, so the suggestion leaves the queue.
pub async fn set_commit(db: &DatabaseConnection, item: Item, sha: &str) -> Result<()> {
    match item {
        Item::Translation(model) => {
            let mut active: translation_suggestions::ActiveModel = model.into();
            active.commit_sha = Set(Some(sha.to_string()));
            active.update(db).await?;
        }
        Item::Project(model) => {
            let mut active: project_suggestions::ActiveModel = (*model).into();
            active.commit_sha = Set(Some(sha.to_string()));
            active.update(db).await?;
        }
    }

    Ok(())
}

pub async fn users_by_id(db: &DatabaseConnection) -> Result<HashMap<i32, users::Model>> {
    let rows = users::Entity::find().all(db).await?;

    Ok(rows.into_iter().map(|user| (user.id, user)).collect())
}

pub async fn projects_by_id(db: &DatabaseConnection) -> Result<HashMap<i32, projects::Model>> {
    let rows = projects::Entity::find().all(db).await?;

    Ok(rows
        .into_iter()
        .map(|project| (project.id, project))
        .collect())
}

/// hash of the English block -> Persian text, of the reviewed translations only.
/// A draft is not final, so it does not go to the repository.
pub async fn reviewed_translations(db: &DatabaseConnection) -> Result<HashMap<String, String>> {
    let rows = translations::Entity::find()
        .filter(translations::Column::Status.eq("reviewed"))
        .all(db)
        .await?;

    Ok(rows.into_iter().map(|row| (row.hash, row.body)).collect())
}

/// The chapters of the newest imported version of the book, and which block
/// (by hash) is in which chapter. A file in the repository is one chapter.
pub struct BookIndex {
    chapters: BTreeMap<String, Vec<String>>,
    files_of_hash: HashMap<String, Vec<String>>,
}

impl BookIndex {
    /// chapter file name -> its block hashes in book order
    pub fn chapters(&self) -> &BTreeMap<String, Vec<String>> {
        &self.chapters
    }

    pub fn order_of(&self, file_name: &str) -> &[String] {
        self.chapters.get(file_name).map_or(&[], Vec::as_slice)
    }

    /// The chapters that contain this block (often just one).
    pub fn files_for(&self, hash: &str) -> &[String] {
        self.files_of_hash.get(hash).map_or(&[], Vec::as_slice)
    }
}

pub async fn load_index(db: &DatabaseConnection) -> Result<BookIndex> {
    let Some(version) = versions::Entity::find().order_by_id_desc().one(db).await? else {
        bail!("no book version is imported; run `just import` first");
    };

    let chapter_rows = chapters::Entity::find()
        .filter(chapters::Column::VersionId.eq(version.id))
        .order_by_asc(chapters::Column::Position)
        .all(db)
        .await?;

    let mut name_of: HashMap<i32, String> = HashMap::new();
    let mut chapter_map: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for chapter in &chapter_rows {
        name_of.insert(chapter.id, chapter.file_name.clone());
        chapter_map.entry(chapter.file_name.clone()).or_default();
    }

    let ids: Vec<i32> = chapter_rows.iter().map(|chapter| chapter.id).collect();

    let block_rows = blocks::Entity::find()
        .filter(blocks::Column::ChapterId.is_in(ids))
        .order_by_asc(blocks::Column::ChapterId)
        .order_by_asc(blocks::Column::Position)
        .all(db)
        .await?;

    let mut files_of_hash: HashMap<String, Vec<String>> = HashMap::new();

    for block in block_rows {
        let Some(file) = name_of.get(&block.chapter_id) else {
            continue;
        };

        chapter_map
            .entry(file.clone())
            .or_default()
            .push(block.hash.clone());

        let files = files_of_hash.entry(block.hash).or_default();
        if !files.contains(file) {
            files.push(file.clone());
        }
    }

    Ok(BookIndex {
        chapters: chapter_map,
        files_of_hash,
    })
}

// ---------- deleted things ----------

/// Deletions that are not in the repository yet, oldest first.
pub async fn pending_removals(db: &DatabaseConnection) -> Result<Vec<repo_removals::Model>> {
    let rows = repo_removals::Entity::find()
        .filter(repo_removals::Column::DoneAt.is_null())
        .order_by_asc(repo_removals::Column::Id)
        .all(db)
        .await?;

    Ok(rows)
}

/// Marks a deletion as done. `sha` is the commit that removed it, or `None`
/// when there was nothing to remove (it was never in the repository, or the
/// thing exists again).
pub async fn finish_removal(
    db: &DatabaseConnection,
    row: repo_removals::Model,
    sha: Option<&str>,
) -> Result<()> {
    let mut active: repo_removals::ActiveModel = row.into();
    active.done_at = Set(Some(chrono::Utc::now().fixed_offset()));
    active.commit_sha = Set(sha.map(str::to_string));
    active.update(db).await?;

    Ok(())
}

/// hash -> when this translation row was last written. A translation that
/// was written after its deletion is a new translation, not the deleted one.
pub async fn translation_times(
    db: &DatabaseConnection,
) -> Result<HashMap<String, DateTimeWithTimeZone>> {
    let rows = translations::Entity::find()
        .select_only()
        .column(translations::Column::Hash)
        .column(translations::Column::UpdatedAt)
        .into_tuple::<(String, DateTimeWithTimeZone)>()
        .all(db)
        .await?;

    Ok(rows.into_iter().collect())
}

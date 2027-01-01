//! `/search?q=…&in=…`: search in the book (Persian and English) and in the
//! practice projects. It is not a page: the search window (`search.js`)
//! calls it and gets the list of results as a piece of HTML.
//!
//! The search runs in memory: the texts are read from the database once,
//! prepared (`SearchIndex`) and kept for a short time. The whole book is a
//! few thousand short blocks, so reading through all of them takes only a few
//! milliseconds, and no extra table has to be kept up to date.

use std::{sync::Arc, time::Duration};

use axum::{
    extract::{Query as UrlQuery, State},
    http::{HeaderMap, header},
    response::{IntoResponse, Redirect, Response},
};
use book_core::{
    BlockKind,
    search::{
        MAX_QUERY_CHARS, Query, code_snippet, code_text, fold, plain_text, snippet, without_spaces,
    },
};
use moka::future::Cache;
use sea_orm::DatabaseConnection;
use serde::Deserialize;

use super::{
    projects::project_entries,
    text::{heading_text, page_href},
};
use crate::{
    error::AppError,
    queries,
    state::AppState,
    views::{self, SearchHit, SearchScope},
};

/// A change made on the site clears the index at once (`content_changed`).
/// This time is only for changes made by another program, such as the importer.
const INDEX_LIFETIME: Duration = Duration::from_secs(5 * 60);

/// More results than this do not help; the reader should add a word.
const MAX_RESULTS: usize = 50;

/// Extra points, so a heading or a title comes before a paragraph.
const TITLE_BONUS: u32 = 30;

/// One searchable piece: a block of a chapter or of a project.
pub struct Entry {
    /// «۴.۱ مالکیت چیست؟» or the title of a project.
    pub place: String,
    /// Where a click on the result goes, without the query.
    pub path: String,
    /// The `id` of the block in that page.
    pub anchor: String,
    /// The text the reader sees first: Persian when translated.
    pub text: Text,
    /// The English original of a translated block.
    pub original: Option<Text>,
    pub is_code: bool,
    pub is_project: bool,
    pub is_title: bool,
}

/// A text and its search form. The form is computed once, not per request.
pub struct Text {
    pub shown: String,
    folded: String,
    /// `folded` without spaces; filled for code only.
    compact: String,
}

impl Text {
    pub fn new(shown: String) -> Self {
        let folded = fold(&shown);

        Self {
            shown,
            folded,
            compact: String::new(),
        }
    }
}

pub struct SearchIndex {
    entries: Vec<Entry>,
}

/// The index, shared by all requests (see `AppState`).
pub type IndexCache = Cache<(), Arc<SearchIndex>>;

pub fn new_cache() -> IndexCache {
    Cache::builder().time_to_live(INDEX_LIFETIME).build()
}

// ---------- building the index ----------

async fn build_index(db: &DatabaseConnection) -> Result<SearchIndex, AppError> {
    let mut entries = book_entries(db).await?;
    entries.extend(project_entries(db).await?);

    for entry in entries.iter_mut().filter(|entry| entry.is_code) {
        entry.text.compact = without_spaces(&entry.text.folded);
    }

    Ok(SearchIndex { entries })
}

async fn book_entries(db: &DatabaseConnection) -> Result<Vec<Entry>, AppError> {
    let Some(version) = queries::latest_version(db).await? else {
        return Ok(Vec::new());
    };

    let chapters = queries::chapters_of(db, version.id).await?;
    let blocks = queries::all_blocks_of(db, version.id).await?;
    let translations = queries::all_translations(db).await?;
    let mut entries = Vec::with_capacity(blocks.len());

    for chapter in &chapters {
        let in_chapter: Vec<_> = blocks
            .iter()
            .filter(|b| b.chapter_id == chapter.id)
            .collect();

        // The title of the chapter: its first heading, Persian if possible.
        let title = in_chapter.iter().find(|b| b.kind == "heading").map_or_else(
            || chapter.file_name.clone(),
            |b| heading_text(translations.get(&b.hash).unwrap_or(&b.source)),
        );
        let title = plain_text(&title, "");
        let path = page_href(&chapter.file_name);

        for block in in_chapter {
            let kind = BlockKind::from_name(&block.kind);
            let defs = &chapter.link_definitions;

            let (text, original, anchor) = match kind {
                BlockKind::Code => (code_text(&block.source), None, code_anchor(block.position)),
                kind if kind.is_translatable() => {
                    let english = plain_text(&block.source, defs);
                    let anchor = format!("b-{}", block.hash);

                    match translations.get(&block.hash) {
                        Some(body) => (plain_text(body, defs), Some(english), anchor),
                        None => (english, None, anchor),
                    }
                }
                // Images, comments and lines: nothing to read.
                _ => continue,
            };

            entries.push(Entry {
                place: title.clone(),
                path: path.clone(),
                anchor,
                text: Text::new(text),
                original: original.map(Text::new),
                is_code: matches!(kind, BlockKind::Code),
                is_project: false,
                is_title: matches!(kind, BlockKind::Heading),
            });
        }
    }

    Ok(entries)
}

/// The `id` of a code block of a chapter. Translatable blocks have `b-<hash>`
/// already; two equal code blocks have the same hash, so the position is used.
pub fn code_anchor(position: i32) -> String {
    format!("c-{position}")
}

// ---------- searching ----------

#[derive(Deserialize)]
pub struct SearchParams {
    #[serde(default)]
    q: String,
    #[serde(default, rename = "in")]
    scope: String,
}

/// The score of one entry, and whether it matched only in the English text.
fn score(entry: &Entry, query: &Query) -> Option<(u32, bool)> {
    let bonus = if entry.is_title { TITLE_BONUS } else { 0 };

    let found = if entry.is_code {
        query.score_code_compact(&entry.text.folded, &entry.text.compact)
    } else {
        query.score(&entry.text.folded)
    };

    if let Some(points) = found {
        return Some((points + bonus, false));
    }

    // Slightly less than the same match in the Persian text.
    let points = query.score(&entry.original.as_ref()?.folded)?;

    Some((points - 1 + bonus, true))
}

fn in_scope(entry: &Entry, scope: SearchScope) -> bool {
    match scope {
        SearchScope::All => true,
        SearchScope::Book => !entry.is_project,
        SearchScope::Projects => entry.is_project,
        SearchScope::Code => entry.is_code,
    }
}

/// The best results and how many entries matched in total.
fn search(index: &SearchIndex, query: &Query, scope: SearchScope) -> (Vec<SearchHit>, usize) {
    let mut found: Vec<(u32, bool, &Entry)> = index
        .entries
        .iter()
        .filter(|entry| in_scope(entry, scope))
        .filter_map(|entry| score(entry, query).map(|(points, english)| (points, english, entry)))
        .collect();
    let total = found.len();

    // A stable sort: equal scores stay in book order.
    found.sort_by_key(|(points, ..)| std::cmp::Reverse(*points));

    let hits = found
        .into_iter()
        .take(MAX_RESULTS)
        .map(|(_, english, entry)| to_hit(entry, english, query))
        .collect();

    (hits, total)
}

/// Snippets are only made for the results that are shown.
fn to_hit(entry: &Entry, english: bool, query: &Query) -> SearchHit {
    let text = match &entry.original {
        Some(original) if english => &original.shown,
        _ => &entry.text.shown,
    };

    // The code of a project is hidden on purpose (the reader should think
    // first), so the result list must not reveal it.
    let pieces = match (entry.is_code, entry.is_project) {
        (true, true) => Vec::new(),
        (true, false) => code_snippet(text, query),
        (false, _) => snippet(text, query),
    };

    SearchHit {
        place: entry.place.clone(),
        path: entry.path.clone(),
        anchor: entry.anchor.clone(),
        pieces,
        is_code: entry.is_code,
        is_project: entry.is_project,
        in_original: english,
    }
}

pub async fn results(
    State(state): State<AppState>,
    UrlQuery(params): UrlQuery<SearchParams>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    // Someone opened the address itself: there is no page to show.
    if headers
        .get("x-requested-with")
        .is_none_or(|value| value != "fetch")
    {
        return Ok(Redirect::to("/").into_response());
    }

    let scope = SearchScope::from_key(&params.scope);
    let input: String = params.q.trim().chars().take(MAX_QUERY_CHARS).collect();

    let results = match Query::new(&input) {
        Some(query) => {
            let index = state
                .search_index
                .try_get_with((), async { build_index(&state.db).await.map(Arc::new) })
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("{e}")))?;

            Some(search(&index, &query, scope))
        }
        None => None,
    };

    let html = views::search_results(&input, results.as_ref());

    // Every query gives another answer; none of them is worth keeping.
    Ok(([(header::CACHE_CONTROL, "private, no-store")], html).into_response())
}

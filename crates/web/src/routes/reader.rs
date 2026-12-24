use std::collections::HashMap;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::Response,
};
use book_core::{BlockKind, render_html_with_ids};
use maud::Html;
use sea_orm::DatabaseConnection;

use super::{
    cache::cached_page_for,
    text::{heading_text, index_position, page_href, persian_digits, translate_url},
};
use crate::{
    auth,
    error::AppError,
    queries, security,
    state::AppState,
    views::{self, Contributor, IndexItem, NavLink, RenderedBlock, Viewer},
};

// ---------- handlers ----------

pub async fn index(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let viewer = viewer_of(&state.db, &headers).await?;

    cached_page_for(&state, viewer, "index", render_index(&state.db, viewer)).await
}

pub async fn chapter(
    State(state): State<AppState>,
    Path(page): Path<String>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    // Cheap check first: a made-up address never reaches the database.
    if !is_valid_page_name(&page) {
        return Err(AppError::NotFound);
    }

    let viewer = viewer_of(&state.db, &headers).await?;
    let name = format!("chapter:{page}");

    cached_page_for(
        &state,
        viewer,
        &name,
        render_chapter(&state.db, &page, viewer),
    )
    .await
}

/// Visitor, contributor or staff? (A blocked user counts as a visitor.)
pub(super) async fn viewer_of(
    db: &DatabaseConnection,
    headers: &HeaderMap,
) -> Result<Viewer, AppError> {
    let viewer = match auth::current_member(db, headers).await? {
        Some(user) => Viewer::of_user(queries::is_staff(&user.role)),
        None => Viewer::Guest,
    };

    Ok(viewer)
}

/// `ch04-01-what-is-ownership.html`: letters, digits, `-`, `_` and `.`.
fn is_valid_page_name(page: &str) -> bool {
    page.len() <= 100
        && page.ends_with(".html")
        && page
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

// ---------- the chapter list (index page and side menu) ----------

/// One item per chapter, in book order: link, title and number label.
/// The index page and the side menu of every chapter both use it.
async fn index_items(
    db: &DatabaseConnection,
    chapters: &[entity::chapters::Model],
) -> Result<Vec<IndexItem>, AppError> {
    let chapter_refs: Vec<&entity::chapters::Model> = chapters.iter().collect();
    let titles = chapter_titles(db, &chapter_refs).await?;

    let items = chapters
        .iter()
        .map(|chapter| {
            let (title, translated) = titles
                .get(&chapter.id)
                .cloned()
                .unwrap_or_else(|| (chapter.file_name.clone(), false));
            let (is_sub, label) = index_position(&chapter.file_name);

            IndexItem {
                href: page_href(&chapter.file_name),
                title,
                translated,
                label,
                is_sub,
            }
        })
        .collect();

    Ok(items)
}

// ---------- the index page ----------

async fn render_index(db: &DatabaseConnection, viewer: Viewer) -> Result<Html, AppError> {
    let version = queries::latest_version(db)
        .await?
        .ok_or(AppError::NotFound)?;
    let chapters = queries::chapters_of(db, version.id).await?;

    let (done, total) = queries::progress(db, version.id).await?;
    let percent = (done * 100).checked_div(total).unwrap_or(0);
    let progress_label = format!(
        "{} از {} بخش ترجمه شده ({}٪)",
        persian_digits(done),
        persian_digits(total),
        persian_digits(percent),
    );

    let items = index_items(db, &chapters).await?;
    let contributors: Vec<Contributor> = queries::translation_contributors(db)
        .await?
        .iter()
        .filter_map(Contributor::from_user)
        .collect();

    let committed_at = version
        .committed_at
        .map(|date| date.to_utc().format("%d/%m/%Y - %H:%M").to_string());

    Ok(views::index(
        &version.commit_sha,
        committed_at.as_deref(),
        &progress_label,
        u32::try_from(percent).unwrap_or(100),
        &items,
        &contributors,
        viewer,
    ))
}

/// `chapter id -> (title, is the title translated?)`
async fn chapter_titles(
    db: &DatabaseConnection,
    chapters: &[&entity::chapters::Model],
) -> Result<HashMap<i32, (String, bool)>, AppError> {
    let chapter_ids = chapters.iter().map(|c| c.id).collect();
    let headings = queries::first_headings(db, chapter_ids).await?;
    let hashes = headings.values().map(|b| b.hash.clone()).collect();
    let translations = queries::translations_for(db, hashes).await?;

    let titles = chapters
        .iter()
        .map(|chapter| {
            let heading = headings.get(&chapter.id);
            let translation = heading.and_then(|h| translations.get(&h.hash));
            let title = match (translation, heading) {
                (Some((body, _status)), _) => heading_text(body),
                (None, Some(h)) => heading_text(&h.source),
                (None, None) => chapter.file_name.clone(),
            };

            (chapter.id, (title, translation.is_some()))
        })
        .collect();

    Ok(titles)
}

// ---------- a chapter page ----------

async fn render_chapter(
    db: &DatabaseConnection,
    page: &str,
    viewer: Viewer,
) -> Result<Html, AppError> {
    let file_name = page
        .strip_suffix(".html")
        .map(|name| format!("{name}.md"))
        .ok_or(AppError::NotFound)?;

    let version = queries::latest_version(db)
        .await?
        .ok_or(AppError::NotFound)?;
    let chapters = queries::chapters_of(db, version.id).await?;
    let index = chapters
        .iter()
        .position(|c| c.file_name == file_name)
        .ok_or(AppError::NotFound)?;
    let current = &chapters[index];

    let blocks = queries::blocks_of(db, current.id).await?;
    let hashes = blocks.iter().map(|b| b.hash.clone()).collect();
    let translations = queries::translations_for(db, hashes).await?;

    let page_path = page_href(&current.file_name);

    let rendered: Vec<RenderedBlock> = blocks
        .iter()
        .map(|block| render_block(block, current, &translations, &page_path, viewer))
        .collect();

    let title = blocks
        .iter()
        .find(|block| block.kind == "heading")
        .map(|block| heading_text(&block.source))
        .unwrap_or_else(|| current.file_name.clone());

    // The same list feeds the side menu and the "previous / next" buttons.
    let toc = index_items(db, &chapters).await?;
    let (previous, next) = neighbour_links(&toc, index);

    Ok(views::chapter(
        &title, &rendered, previous, next, &toc, &page_path, viewer,
    ))
}

/// `/suggest/translation?hash=…&back=…`: the form of a contributor.
fn suggest_url(hash: &str, back: &str) -> String {
    format!(
        "/suggest/translation?hash={}&back={}",
        urlencoding::encode(hash),
        urlencoding::encode(back),
    )
}

/// Staff go to the direct form (`new` / `edit`), contributors to the
/// suggestion form.
fn form_url(staff: bool, mode: &str, hash: &str, back: &str) -> String {
    if staff {
        translate_url(mode, hash, back)
    } else {
        suggest_url(hash, back)
    }
}

/// Turns one block into HTML plus the controls of the viewer.
fn render_block(
    block: &entity::blocks::Model,
    chapter: &entity::chapters::Model,
    translations: &HashMap<String, (String, String)>,
    page_path: &str,
    viewer: Viewer,
) -> RenderedBlock {
    let kind = BlockKind::from_name(&block.kind);
    let translatable = kind.is_translatable();

    let translation = translations.get(&block.hash).filter(|_| translatable);
    let source = translation.map_or(block.source.as_str(), |(body, _)| body.as_str());
    let translated = translation.is_some();

    let staff = viewer.is_staff();
    let member = viewer.is_member();

    // The status color and the delete / review buttons are for staff only.
    // For visitors everything below stays empty, so no control is rendered.
    let reviewed =
        staff && translation.is_some_and(|(_, status)| status == queries::STATUS_REVIEWED);
    let can_manage = staff && translatable && translated;

    // Staff edit directly; a contributor gets the suggestion form.
    let translate_href = (member && translatable && !translated)
        .then(|| form_url(staff, "new", &block.hash, page_path));
    let edit_href = (member && translatable && translated)
        .then(|| form_url(staff, "edit", &block.hash, page_path));
    let delete_hash = can_manage.then(|| block.hash.clone());
    let status_hash = can_manage.then(|| block.hash.clone());

    // The id of a heading must come from the English text (`block.source`),
    // not from the translation, so links like `page.html#some-id` keep working.
    let raw_html = render_html_with_ids(&kind, source, &block.source, &chapter.link_definitions);

    let html = if translated {
        security::sanitize_html(&raw_html)
    } else {
        raw_html
    };

    RenderedBlock {
        hash: block.hash.clone(),
        html: lazy_images(&html),
        translated,
        translatable,
        translate_href,
        edit_href,
        delete_hash,
        reviewed,
        status_hash,
    }
}

fn lazy_images(html: &str) -> String {
    html.replace("<img ", "<img loading=\"lazy\" decoding=\"async\" ")
}

/// The "previous" and "next" buttons at the bottom of a chapter.
/// `toc` is in the same order as the chapters, so `index` fits both.
fn neighbour_links(toc: &[IndexItem], index: usize) -> (Option<NavLink>, Option<NavLink>) {
    let link = |item: &IndexItem| NavLink {
        href: item.href.clone(),
        title: item.title.clone(),
        translated: item.translated,
    };

    let previous = index.checked_sub(1).and_then(|i| toc.get(i)).map(link);
    let next = toc.get(index + 1).map(link);

    (previous, next)
}

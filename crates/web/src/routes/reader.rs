use std::collections::{HashMap, HashSet};

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::Response,
};
use book_core::{BlockKind, render_html_with_ids};
use maud::Html;
use sea_orm::DatabaseConnection;
use serde_json::json;

use super::{
    cache::cached_page_for,
    outline::register_heading,
    search::code_anchor,
    text::{heading_text, index_position, page_href, persian_digits, translate_url},
};
use crate::{
    auth,
    error::AppError,
    queries, security,
    state::AppState,
    views::{
        self, Contributor, IndexItem, ItemProgress, NavLink, OutlineItem, RenderedBlock, Seo,
        Viewer,
    },
};

/// A chapter with less translation than this is mostly the English original,
/// which search engines already know. It is not listed until it grows.
const MIN_INDEXED_PERCENT: u64 = 50;

/// Used by the chapter page and by the sitemap, so both always agree.
pub(super) fn is_indexable(translated: u64, total: u64) -> bool {
    total > 0 && translated * 100 >= total * MIN_INDEXED_PERCENT
}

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
                // Only the index page fills this (see `render_index`).
                progress: None,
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

    let counts = queries::translation_counts(db, version.id).await?;
    let done: u64 = counts.values().map(|c| c.translated).sum();
    let total: u64 = counts.values().map(|c| c.total).sum();
    let percent = (done * 100).checked_div(total).unwrap_or(0);
    let progress_label = format!(
        "{} از {} بخش ترجمه شده ({}٪)",
        persian_digits(done),
        persian_digits(total),
        persian_digits(percent),
    );

    let mut items = index_items(db, &chapters).await?;

    // `items` has the same order as `chapters`. A chapter with nothing to
    // translate is not in `counts`, so it gets no badge.
    for (item, chapter) in items.iter_mut().zip(&chapters) {
        item.progress = counts.get(&chapter.id).map(|count| ItemProgress {
            translated: badge_percent(count.translated, count.total),
            reviewed: badge_percent(count.reviewed, count.total),
        });
    }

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

/// The percent of one badge, rounded down, so 100 means really complete.
/// A chapter with any work at all shows at least 1, never 0.
fn badge_percent(done: u64, total: u64) -> u32 {
    if done == 0 || total == 0 {
        return 0;
    }

    u32::try_from((done * 100 / total).clamp(1, 100)).unwrap_or(100)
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

    let mut rendered: Vec<RenderedBlock> = blocks
        .iter()
        .map(|block| render_block(block, current, &translations, &page_path, viewer))
        .collect();

    // The title of the tab and of search results comes from the heading the
    // reader sees: the Persian one when it is translated. The rendered HTML
    // is used, so Markdown marks such as backticks do not reach the title.
    let title = rendered
        .iter()
        .zip(&blocks)
        .find(|(_, block)| block.kind == "heading")
        .map(|(item, _)| views::description_from_html(&item.html))
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| current.file_name.clone());

    promote_first_heading(&mut rendered, &blocks);
    let seo = chapter_seo(&title, &rendered, &blocks, &page_path);
    // After `promote_first_heading`, so the panel sees the final levels.
    let outline = chapter_outline(&mut rendered, &blocks);

    // The same list feeds the side menu and the "previous / next" buttons.
    let toc = index_items(db, &chapters).await?;
    let neighbours = neighbour_links(&toc, index);

    Ok(views::chapter(
        &seo, &rendered, neighbours, &toc, &outline, &page_path, viewer,
    ))
}

/// The headings of the chapter, for the panel on the left.
/// It may change the `id` of a repeated heading (see `register_heading`).
fn chapter_outline(
    rendered: &mut [RenderedBlock],
    blocks: &[entity::blocks::Model],
) -> Vec<OutlineItem> {
    let mut used = HashSet::new();

    rendered
        .iter_mut()
        .zip(blocks)
        .filter(|(_, block)| block.kind == "heading")
        .filter_map(|(item, _)| register_heading(&mut item.html, &mut used))
        .map(|heading| OutlineItem {
            level: heading.level,
            href: format!("#{}", heading.id),
            text: heading.text,
            other_page: None,
        })
        .collect()
}

/// Most pages of the book start with `##`, so they have no `<h1>`.
/// Search engines and screen readers expect exactly one main heading.
fn promote_first_heading(rendered: &mut [RenderedBlock], blocks: &[entity::blocks::Model]) {
    let heading = rendered
        .iter_mut()
        .zip(blocks)
        .find(|(_, block)| block.kind == "heading");

    if let Some((item, _)) = heading
        && item.html.starts_with("<h2")
    {
        item.html = item
            .html
            .replacen("<h2", "<h1", 1)
            .replacen("</h2>", "</h1>", 1);
    }
}

fn chapter_seo(
    title: &str,
    rendered: &[RenderedBlock],
    blocks: &[entity::blocks::Model],
    page_path: &str,
) -> Seo {
    let translatable = rendered.iter().filter(|b| b.translatable).count() as u64;
    let translated = rendered.iter().filter(|b| b.translated).count() as u64;

    // The first translated paragraph; without one, the first paragraph.
    let paragraphs = || {
        rendered
            .iter()
            .zip(blocks)
            .filter(|(_, block)| block.kind == "paragraph")
            .map(|(item, _)| item)
    };
    let description = paragraphs()
        .find(|item| item.translated)
        .or_else(|| paragraphs().next())
        .map(|item| views::description_from_html(&item.html))
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| format!("{title} از کتاب زبان برنامه‌نویسی Rust به فارسی"));

    Seo {
        title: title.to_string(),
        description: description.clone(),
        path: page_path.to_string(),
        og_type: "article",
        index: is_indexable(translated, translatable),
        breadcrumbs: vec![
            (views::SITE_NAME.to_string(), "/".to_string()),
            (title.to_string(), page_path.to_string()),
        ],
        data: Some(json!({
            "@context": "https://schema.org",
            "@type": "TechArticle",
            "headline": title,
            "description": description,
            "inLanguage": "fa",
            "isAccessibleForFree": true,
        })),
    }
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
    } else if matches!(kind, BlockKind::Code) {
        // Translatable blocks get their `id` from the view; a code block has
        // no wrapper, so the search needs one on the `<pre>` itself.
        with_id(&raw_html, &code_anchor(block.position))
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

/// Adds `id="…"` to the first tag of `html`.
pub(super) fn with_id(html: &str, id: &str) -> String {
    match html.find([' ', '>']) {
        Some(at) if html.starts_with('<') => {
            format!("{} id=\"{id}\"{}", &html[..at], &html[at..])
        }
        _ => html.to_string(),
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

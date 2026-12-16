use axum::{
    Router,
    extract::{Path, State},
    routing::get,
};
use book_core::{BlockKind, render_html};
use maud::Markup;
use tower_http::{services::ServeDir, trace::TraceLayer};

use crate::{
    error::AppError,
    queries,
    state::AppState,
    views::{self, IndexItem, NavLink, RenderedBlock},
};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/book/{page}", get(chapter))
        .route("/health", get(health))
        .nest_service("/book/img", ServeDir::new("upstream/book/src/img"))
        .nest_service("/static", ServeDir::new("static"))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn health(State(state): State<AppState>) -> Result<&'static str, AppError> {
    state.db.ping().await?;
    Ok("ok")
}

/// `ch04-01-foo.md` -> `/book/ch04-01-foo.html`
fn page_href(file_name: &str) -> String {
    format!("/book/{}", file_name.replace(".md", ".html"))
}

/// `# Title` -> `Title`
fn heading_text(markdown: &str) -> String {
    markdown.trim_start_matches('#').trim().to_string()
}

async fn index(State(state): State<AppState>) -> Result<Markup, AppError> {
    let db = &state.db;
    let version = queries::latest_version(db)
        .await?
        .ok_or(AppError::NotFound)?;
    let chapters = queries::chapters_of(db, version.id).await?;

    let chapter_ids = chapters.iter().map(|c| c.id).collect();
    let headings = queries::first_headings(db, chapter_ids).await?;
    let hashes = headings.values().map(|b| b.hash.clone()).collect();
    let translations = queries::translations_for(db, hashes).await?;

    let items: Vec<IndexItem> = chapters
        .iter()
        .map(|chapter| {
            let heading = headings.get(&chapter.id);
            let translation = heading.and_then(|h| translations.get(&h.hash));
            let title = match (translation, heading) {
                (Some(body), _) => heading_text(body),
                (None, Some(h)) => heading_text(&h.source),
                (None, None) => chapter.file_name.clone(),
            };

            IndexItem {
                href: page_href(&chapter.file_name),
                title,
                translated: translation.is_some(),
            }
        })
        .collect();

    Ok(views::index(&version.commit_sha, &items))
}

async fn chapter(
    State(state): State<AppState>,
    Path(page): Path<String>,
) -> Result<Markup, AppError> {
    let db = &state.db;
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

    let rendered: Vec<RenderedBlock> = blocks
        .iter()
        .map(|block| {
            let kind = kind_from_str(&block.kind);
            let translation = translations.get(&block.hash);
            let source = translation.map_or(block.source.as_str(), |body| body.as_str());

            RenderedBlock {
                html: render_html(&kind, source, &current.link_definitions),
                translated: translation.is_some(),
                translatable: matches!(
                    kind,
                    BlockKind::Heading | BlockKind::Paragraph | BlockKind::Quote |
                    BlockKind::List | BlockKind::Table
                ),
            }
        })
        .collect();

    let title = blocks
        .iter()
        .find(|block| block.kind == "heading")
        .map(|block| heading_text(&block.source))
        .unwrap_or_else(|| current.file_name.clone());

    let nav = |chapter: &entity::chapters::Model| NavLink {
        href: page_href(&chapter.file_name),
        title: chapter.file_name.trim_end_matches(".md").to_string(),
    };
    let previous = index.checked_sub(1).map(|i| nav(&chapters[i]));
    let next = chapters.get(index + 1).map(nav);

    Ok(views::chapter(&title, &rendered, previous, next))
}

fn kind_from_str(kind: &str) -> BlockKind {
    match kind {
        "heading" => BlockKind::Heading,
        "paragraph" => BlockKind::Paragraph,
        "code" => BlockKind::Code,
        "quote" => BlockKind::Quote,
        "html" => BlockKind::Html,
        "list" => BlockKind::List,
        "table" => BlockKind::Table,
        _ => BlockKind::Other,
    }
}

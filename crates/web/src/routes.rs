use axum::{
    Form, Router,
    extract::{Path, Query, State},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use book_core::{BlockKind, render_html};
use maud::Markup;
use sea_orm::DatabaseConnection;
use serde::Deserialize;
use tower_http::{services::ServeDir, trace::TraceLayer};

use crate::{
    error::AppError,
    queries,
    state::AppState,
    views::{self, FormMode, IndexItem, NavLink, RenderedBlock},
};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/book/{page}", get(chapter))
        .route(
            "/book/translate/new",
            get(translate_new_get).post(translate_new_post),
        )
        .route(
            "/book/translate/edit",
            get(translate_edit_get).post(translate_edit_post),
        )
        .route("/book/translate/delete", post(translate_delete_post))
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

    let page_path = page_href(&current.file_name);

    let rendered: Vec<RenderedBlock> = blocks
        .iter()
        .map(|block| {
            let kind = kind_from_str(&block.kind);
            let translation = translations.get(&block.hash);
            let source = translation.map_or(block.source.as_str(), |body| body.as_str());

            let translatable = matches!(
                kind,
                BlockKind::Heading
                    | BlockKind::Paragraph
                    | BlockKind::Quote
                    | BlockKind::List
                    | BlockKind::Table
            );

            let translated = translation.is_some();

            let translate_href = if translatable && !translated {
                Some(format!(
                    "/book/translate/new?hash={}&back={}",
                    urlencoding::encode(&block.hash),
                    urlencoding::encode(&page_path),
                ))
            } else {
                None
            };

            let edit_href = if translatable && translated {
                Some(format!(
                    "/book/translate/edit?hash={}&back={}",
                    urlencoding::encode(&block.hash),
                    urlencoding::encode(&page_path),
                ))
            } else {
                None
            };

            let delete_hash = if translatable && translated {
                Some(block.hash.clone())
            } else {
                None
            };

            RenderedBlock {
                html: render_html(&kind, source, &current.link_definitions),
                translated,
                translatable,
                translate_href,
                edit_href,
                delete_hash,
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

    Ok(views::chapter(
        &title, &rendered, previous, next, &page_path,
    ))
}

#[derive(Deserialize)]
pub struct TranslateQuery {
    pub hash: String,
    pub back: String,
    pub error: Option<String>,
}

#[derive(Deserialize)]
pub struct TranslateForm {
    pub hash: String,
    pub back: String,
    #[serde(rename = "translate-box")]
    pub translate_box: String,
}

#[derive(Deserialize)]
pub struct DeleteForm {
    pub hash: String,
    pub back: String,
}

async fn validate_back(db: &DatabaseConnection, back: &str) -> Result<Option<String>, AppError> {
    let Some(file_stem) = back
        .strip_prefix("/book/")
        .and_then(|s| s.strip_suffix(".html"))
    else {
        return Ok(None);
    };

    if file_stem.is_empty()
        || !file_stem
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
        || file_stem.contains("..")
    {
        return Ok(None);
    }

    let expected_md = format!("{file_stem}.md");
    let version = queries::latest_version(db)
        .await?
        .ok_or(AppError::NotFound)?;
    let chapters = queries::chapters_of(db, version.id).await?;

    if chapters.iter().any(|c| c.file_name == expected_md) {
        Ok(Some(back.to_string()))
    } else {
        Ok(None)
    }
}

fn error_message(code: &str) -> &'static str {
    match code {
        "duplicate" => "این ترجمه قبلاً ثبت شده است.",
        "empty" => "متن ترجمه نمی‌تواند خالی باشد.",
        "too_long" => "متن ترجمه بیش از حد طولانی است.",
        _ => "خطایی رخ داد. لطفاً دوباره تلاش کنید.",
    }
}

async fn translate_new_get(
    State(state): State<AppState>,
    Query(query): Query<TranslateQuery>,
) -> Result<Markup, AppError> {
    let db = &state.db;

    let back = validate_back(db, &query.back)
        .await?
        .ok_or(AppError::NotFound)?;

    let block = queries::block_by_hash(db, &query.hash)
        .await?
        .ok_or(AppError::NotFound)?;

    let error = query.error.as_deref().map(error_message);

    Ok(views::translate_form(
        FormMode::New,
        &block.source,
        "",
        &query.hash,
        &back,
        error,
    ))
}

async fn translate_new_post(
    State(state): State<AppState>,
    Form(form): Form<TranslateForm>,
) -> Result<Response, AppError> {
    let db = &state.db;

    let back = validate_back(db, &form.back)
        .await?
        .ok_or(AppError::NotFound)?;

    queries::block_by_hash(db, &form.hash)
        .await?
        .ok_or(AppError::NotFound)?;

    let body = form.translate_box.trim();
    if body.is_empty() {
        return Ok(redirect_form_error("new", &form.hash, &back, "empty"));
    }

    if body.len() > 100_000 {
        return Ok(redirect_form_error("new", &form.hash, &back, "too_long"));
    }

    if queries::translation_by_hash(db, &form.hash)
        .await?
        .is_some()
    {
        return Ok(redirect_form_error("new", &form.hash, &back, "duplicate"));
    }

    match queries::insert_translation(db, form.hash.clone(), body.to_string()).await {
        Ok(_) => Ok(Redirect::to(&back).into_response()),
        Err(e) if is_unique_violation(&e) => {
            Ok(redirect_form_error("new", &form.hash, &back, "duplicate"))
        }
        Err(e) => Err(AppError::Internal(e)),
    }
}

async fn translate_edit_get(
    State(state): State<AppState>,
    Query(query): Query<TranslateQuery>,
) -> Result<Markup, AppError> {
    let db = &state.db;

    let back = validate_back(db, &query.back)
        .await?
        .ok_or(AppError::NotFound)?;

    let block = queries::block_by_hash(db, &query.hash)
        .await?
        .ok_or(AppError::NotFound)?;

    let existing = queries::translation_by_hash(db, &query.hash)
        .await?
        .ok_or(AppError::NotFound)?;

    let error = query.error.as_deref().map(error_message);

    Ok(views::translate_form(
        FormMode::Edit,
        &block.source,
        &existing.body,
        &query.hash,
        &back,
        error,
    ))
}

async fn translate_edit_post(
    State(state): State<AppState>,
    Form(form): Form<TranslateForm>,
) -> Result<Response, AppError> {
    let db = &state.db;

    let back = validate_back(db, &form.back)
        .await?
        .ok_or(AppError::NotFound)?;

    queries::block_by_hash(db, &form.hash)
        .await?
        .ok_or(AppError::NotFound)?;

    let body = form.translate_box.trim();
    if body.is_empty() {
        return Ok(redirect_form_error("edit", &form.hash, &back, "empty"));
    }
    if body.len() > 100_000 {
        return Ok(redirect_form_error("edit", &form.hash, &back, "too_long"));
    }

    match queries::update_translation(db, &form.hash, body.to_string()).await {
        Ok(Some(_)) => Ok(Redirect::to(&back).into_response()),
        Ok(None) => Ok(Redirect::to(&back).into_response()),
        Err(e) => Err(AppError::Internal(e)),
    }
}

async fn translate_delete_post(
    State(state): State<AppState>,
    Form(form): Form<DeleteForm>,
) -> Result<Response, AppError> {
    let db = &state.db;

    let back = validate_back(db, &form.back)
        .await?
        .ok_or(AppError::NotFound)?;

    queries::delete_translation(db, &form.hash).await?;

    Ok(Redirect::to(&back).into_response())
}

fn redirect_form_error(mode: &str, hash: &str, back: &str, code: &str) -> Response {
    let url = format!(
        "/book/translate/{}?hash={}&back={}&error={}",
        mode,
        urlencoding::encode(hash),
        urlencoding::encode(back),
        code,
    );
    Redirect::to(&url).into_response()
}

fn is_unique_violation(err: &anyhow::Error) -> bool {
    use sea_orm::DbErr;
    matches!(
        err.downcast_ref::<DbErr>(),
        Some(DbErr::RecordNotInserted) | Some(DbErr::Exec(_))
    ) && err.to_string().to_lowercase().contains("unique")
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

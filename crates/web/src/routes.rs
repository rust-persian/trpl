use axum::{
    Extension, Form, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Path, Query, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use book_core::{BlockKind, render_html};
use maud::Markup;
use sea_orm::DatabaseConnection;
use serde::Deserialize;
use std::collections::HashMap;
use tower_http::{
    compression::{
        CompressionLayer,
        predicate::{DefaultPredicate, NotForContentType, Predicate},
    },
    services::ServeDir,
    set_header::SetResponseHeaderLayer,
    trace::TraceLayer,
};

use crate::{
    MIN_PASSWORD_LEN,
    auth::{self, CurrentUser},
    error::AppError,
    queries, security,
    state::AppState,
    views::{self, DraftNote, DraftRow, FormMode, IndexItem, NavLink, RenderedBlock, UserRow},
};

const CSP: &str = "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; \
                   connect-src 'self' https://play.rust-lang.org; \
                   object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'";

/// The drafts page is the only non-chapter page the translate forms may return to.
const DRAFTS_PATH: &str = "/admin/drafts";

pub fn router(state: AppState) -> Router {
    // Everything here needs a logged-in admin.
    let admin = Router::new()
        .route("/admin", get(admin_dashboard))
        .route("/admin/users", get(users_get))
        .route("/admin/users/new", post(users_create_post))
        .route("/admin/users/delete", post(users_delete_post))
        .route("/admin/drafts", get(drafts_get))
        .route("/admin/drafts/review", post(drafts_review_post))
        .route("/admin/orphans", get(orphans_get))
        .route("/admin/orphans/delete", post(orphans_delete_post))
        .route("/admin/orphans/delete-all", post(orphans_delete_all_post))
        .route(
            "/book/translate/new",
            get(translate_new_get).post(translate_new_post),
        )
        .route(
            "/book/translate/edit",
            get(translate_edit_get).post(translate_edit_post),
        )
        .route("/book/translate/delete", post(translate_delete_post))
        .route("/book/translate/status", post(translate_status_post))
        .layer(DefaultBodyLimit::max(256 * 1024))
        .route_layer(middleware::from_fn(security::check_origin))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_admin,
        ));

    // Login and logout are public. Small body limit: the password is hashed
    // with Argon2, so huge bodies must not reach it.
    let login = Router::new()
        .route("/admin/login", get(login_get).post(login_post))
        .route("/admin/logout", post(logout_post))
        .layer(DefaultBodyLimit::max(16 * 1024))
        .route_layer(middleware::from_fn(security::check_origin));

    let assets = Router::new()
        .nest_service("/book/img", ServeDir::new("upstream/book/src/img"))
        .nest_service("/static", ServeDir::new("static"))
        .layer(middleware::from_fn(static_cache_control));

    let compression = CompressionLayer::new()
        .compress_when(DefaultPredicate::new().and(NotForContentType::new("font/")));

    Router::new()
        .route("/", get(index))
        .route("/book/{page}", get(chapter))
        .route("/health", get(health))
        .merge(admin)
        .merge(login)
        .merge(assets)
        .layer(security_header("content-security-policy", CSP))
        .layer(security_header("x-content-type-options", "nosniff"))
        .layer(security_header("x-frame-options", "DENY"))
        .layer(security_header("referrer-policy", "same-origin"))
        .layer(compression)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

fn security_header(name: &'static str, value: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::if_not_present(
        header::HeaderName::from_static(name),
        HeaderValue::from_static(value),
    )
}

/// fonts: 1 year
///
/// images: 1 day
///
/// CSS and JS: Last-Modified
async fn static_cache_control(request: Request, next: Next) -> Response {
    let path = request.uri().path().to_owned();
    let mut response = next.run(request).await;

    if response.status().is_success() {
        let value = if path.starts_with("/static/fonts/") {
            "public, max-age=31536000, immutable"
        } else if path.starts_with("/book/img/") {
            "public, max-age=86400"
        } else {
            "no-cache"
        };

        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static(value));
    }

    response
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

fn persian_digits(n: u32) -> String {
    n.to_string()
        .chars()
        .map(|c| match c.to_digit(10) {
            Some(d) => char::from_u32('۰' as u32 + d).unwrap_or(c),
            None => c,
        })
        .collect()
}

/// `ch04-00-foo.md`   -> (false, «۴»)
/// `ch04-01-foo.md`   -> (true,  «۴.۱»)
/// `appendix-01-x.md` -> (true,  «پ.۱»)
/// `title-page.md`    -> (false, «•»)
fn index_position(file_name: &str) -> (bool, String) {
    let stem = file_name.trim_end_matches(".md");
    let mut parts = stem.splitn(3, '-');
    let first = parts.next().unwrap_or_default();
    let second = parts.next().unwrap_or_default();

    if let Some(chapter_no) = first.strip_prefix("ch").and_then(|n| n.parse::<u32>().ok()) {
        let section_no = second.parse::<u32>().unwrap_or(0);

        return if chapter_no == 0 && section_no == 0 {
            (false, "•".to_string())
        } else if section_no == 0 {
            (false, persian_digits(chapter_no))
        } else {
            (
                true,
                format!(
                    "{}.{}",
                    persian_digits(chapter_no),
                    persian_digits(section_no)
                ),
            )
        };
    }

    if first == "appendix" {
        let section_no = second.parse::<u32>().unwrap_or(0);

        return if section_no == 0 {
            (false, "پ".to_string())
        } else {
            (true, format!("پ.{}", persian_digits(section_no)))
        };
    }

    (false, "•".to_string())
}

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

fn lazy_images(html: &str) -> String {
    html.replace("<img ", "<img loading=\"lazy\" decoding=\"async\" ")
}

fn is_translatable(kind: &BlockKind) -> bool {
    matches!(
        kind,
        BlockKind::Heading
            | BlockKind::Paragraph
            | BlockKind::Quote
            | BlockKind::List
            | BlockKind::Table
    )
}

async fn translatable_block(
    db: &DatabaseConnection,
    hash: &str,
) -> Result<entity::blocks::Model, AppError> {
    let block = queries::block_by_hash(db, hash)
        .await?
        .ok_or(AppError::NotFound)?;

    if !is_translatable(&kind_from_str(&block.kind)) {
        return Err(AppError::NotFound);
    }

    Ok(block)
}

// ---------- public pages (the reader) ----------

/// The cache holds two variants of every page: the admin one has edit controls.
fn cache_key(admin: bool, name: &str) -> String {
    format!("{}:{name}", if admin { "admin" } else { "public" })
}

async fn index(State(state): State<AppState>, headers: HeaderMap) -> Result<Html<Bytes>, AppError> {
    let admin = auth::current_admin(&state.db, &headers).await?.is_some();
    let key = cache_key(admin, "index");

    if let Some(page) = state.pages.get(&key).await {
        return Ok(Html(page));
    }

    let page = Bytes::from(render_index(&state.db, admin).await?.into_string());
    state.pages.insert(key, page.clone()).await;

    Ok(Html(page))
}

async fn render_index(db: &DatabaseConnection, admin: bool) -> Result<Markup, AppError> {
    let version = queries::latest_version(db)
        .await?
        .ok_or(AppError::NotFound)?;
    let chapters = queries::chapters_of(db, version.id).await?;

    let (done, total) = queries::progress(db, version.id).await?;
    let percent = (done * 100).checked_div(total).unwrap_or(0);
    let progress_label = format!(
        "{} از {} بخش ترجمه شده ({}٪)",
        persian_digits(u32::try_from(done).unwrap_or(u32::MAX)),
        persian_digits(u32::try_from(total).unwrap_or(u32::MAX)),
        persian_digits(u32::try_from(percent).unwrap_or(100)),
    );

    let chapter_refs: Vec<&entity::chapters::Model> = chapters.iter().collect();
    let titles = chapter_titles(db, &chapter_refs).await?;

    let items: Vec<IndexItem> = chapters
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

    let committed_at = version
        .committed_at
        .map(|date| date.to_utc().format("%d/%m/%Y - %H:%M").to_string());

    Ok(views::index(
        &version.commit_sha,
        committed_at.as_deref(),
        &progress_label,
        u32::try_from(percent).unwrap_or(100),
        &items,
        admin,
    ))
}

async fn chapter(
    State(state): State<AppState>,
    Path(page): Path<String>,
    headers: HeaderMap,
) -> Result<Html<Bytes>, AppError> {
    let admin = auth::current_admin(&state.db, &headers).await?.is_some();
    let key = cache_key(admin, &format!("chapter:{page}"));

    if let Some(cached) = state.pages.get(&key).await {
        return Ok(Html(cached));
    }

    let body = Bytes::from(render_chapter(&state.db, &page, admin).await?.into_string());
    state.pages.insert(key, body.clone()).await;

    Ok(Html(body))
}

async fn render_chapter(
    db: &DatabaseConnection,
    page: &str,
    admin: bool,
) -> Result<Markup, AppError> {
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
            let translatable = is_translatable(&kind);

            let translation = translations.get(&block.hash).filter(|_| translatable);
            let source = translation.map_or(block.source.as_str(), |(body, _)| body.as_str());
            let translated = translation.is_some();

            // Everything below is for admins only. For visitors these stay
            // empty, so no control (and no status color) is ever rendered.
            let reviewed =
                admin && translation.is_some_and(|(_, status)| status == queries::STATUS_REVIEWED);

            let translate_href = (admin && translatable && !translated).then(|| {
                format!(
                    "/book/translate/new?hash={}&back={}",
                    urlencoding::encode(&block.hash),
                    urlencoding::encode(&page_path),
                )
            });

            let edit_href = (admin && translatable && translated).then(|| {
                format!(
                    "/book/translate/edit?hash={}&back={}",
                    urlencoding::encode(&block.hash),
                    urlencoding::encode(&page_path),
                )
            });

            let delete_hash = (admin && translatable && translated).then(|| block.hash.clone());
            let status_hash = (admin && translatable && translated).then(|| block.hash.clone());

            let raw_html = render_html(&kind, source, &current.link_definitions);
            let html = if translated {
                security::sanitize_html(&raw_html)
            } else {
                raw_html
            };

            RenderedBlock {
                html: lazy_images(&html),
                translated,
                translatable,
                translate_href,
                edit_href,
                delete_hash,
                reviewed,
                status_hash,
            }
        })
        .collect();

    let title = blocks
        .iter()
        .find(|block| block.kind == "heading")
        .map(|block| heading_text(&block.source))
        .unwrap_or_else(|| current.file_name.clone());

    let neighbours: Vec<&entity::chapters::Model> = index
        .checked_sub(1)
        .map(|i| &chapters[i])
        .into_iter()
        .chain(chapters.get(index + 1))
        .collect();
    let titles = chapter_titles(db, &neighbours).await?;

    let nav = |chapter: &entity::chapters::Model| {
        let (title, translated) = titles
            .get(&chapter.id)
            .cloned()
            .unwrap_or_else(|| (chapter.file_name.trim_end_matches(".md").to_string(), false));

        NavLink {
            href: page_href(&chapter.file_name),
            title,
            translated,
        }
    };
    let previous = index.checked_sub(1).map(|i| nav(&chapters[i]));
    let next = chapters.get(index + 1).map(nav);

    Ok(views::chapter(
        &title, &rendered, previous, next, &page_path, admin,
    ))
}

// ---------- login / logout ----------

#[derive(Deserialize)]
pub struct LoginForm {
    pub email: String,
    pub password: String,
}

async fn login_get(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if auth::current_admin(&state.db, &headers).await?.is_some() {
        return Ok(Redirect::to("/admin").into_response());
    }

    Ok(views::login(None).into_response())
}

async fn login_post(
    State(state): State<AppState>,
    Form(form): Form<LoginForm>,
) -> Result<Response, AppError> {
    let email = form.email.trim().to_lowercase();
    let user = queries::user_by_email(&state.db, &email).await?;

    // Always verify a hash, even for an unknown email (see `auth::dummy_hash`).
    let hash = user
        .as_ref()
        .map_or(auth::dummy_hash(), |u| u.password_hash.as_str());
    let valid = auth::verify_password(&form.password, hash);

    match user {
        Some(user) if valid && user.is_admin => {
            let token = auth::create_session(&state.db, user.id).await?;
            let mut response = Redirect::to("/admin").into_response();

            response.headers_mut().insert(
                header::SET_COOKIE,
                auth::session_cookie(&token, state.cookie_secure),
            );

            Ok(response)
        }
        _ => Ok((
            StatusCode::UNAUTHORIZED,
            views::login(Some("ایمیل یا رمز عبور درست نیست.")),
        )
            .into_response()),
    }
}

async fn logout_post(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    auth::destroy_session(&state.db, &headers).await?;

    let mut response = Redirect::to("/").into_response();
    response
        .headers_mut()
        .insert(header::SET_COOKIE, auth::clear_cookie(state.cookie_secure));

    Ok(response)
}

// ---------- admin panel ----------

async fn admin_dashboard(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
) -> Result<Markup, AppError> {
    let draft_count = queries::draft_translations(&state.db).await?.len();

    Ok(views::admin_dashboard(&me.email, draft_count))
}

#[derive(Deserialize)]
pub struct AdminQuery {
    pub error: Option<String>,
}

#[derive(Deserialize)]
pub struct NewUserForm {
    pub email: String,
    pub password: String,
    /// A checkbox: present ("on") when checked, missing otherwise.
    pub is_admin: Option<String>,
}

#[derive(Deserialize)]
pub struct DeleteUserForm {
    pub id: i32,
}

fn user_error_message(code: &str) -> &'static str {
    match code {
        "invalid_email" => "ایمیل معتبر نیست.",
        "weak_password" => "رمز عبور باید حداقل ۱۲ کاراکتر باشد.",
        "duplicate" => "این ایمیل قبلاً ثبت شده است.",
        "delete_self" => "نمی‌توانید حساب خودتان را حذف کنید.",
        _ => "خطایی رخ داد. لطفاً دوباره تلاش کنید.",
    }
}

fn redirect_users(code: &str) -> Response {
    Redirect::to(&format!("/admin/users?error={code}")).into_response()
}

async fn users_get(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Query(query): Query<AdminQuery>,
) -> Result<Markup, AppError> {
    let rows: Vec<UserRow> = queries::list_users(&state.db)
        .await?
        .into_iter()
        .map(|user| UserRow {
            id: user.id,
            is_self: user.id == me.id,
            email: user.email,
            is_admin: user.is_admin,
            created_at: user
                .created_at
                .to_utc()
                .format("%d/%m/%Y - %H:%M")
                .to_string(),
        })
        .collect();

    let error = query.error.as_deref().map(user_error_message);

    Ok(views::users(&rows, error))
}

async fn users_create_post(
    State(state): State<AppState>,
    Form(form): Form<NewUserForm>,
) -> Result<Response, AppError> {
    let db = &state.db;
    let email = form.email.trim().to_lowercase();

    if !email.contains('@') || email.len() > 254 {
        return Ok(redirect_users("invalid_email"));
    }

    if form.password.chars().count() < MIN_PASSWORD_LEN {
        return Ok(redirect_users("weak_password"));
    }

    if queries::user_by_email(db, &email).await?.is_some() {
        return Ok(redirect_users("duplicate"));
    }

    let hash = auth::hash_password(&form.password)?;
    queries::create_user(db, email, hash, form.is_admin.is_some()).await?;

    Ok(Redirect::to("/admin/users").into_response())
}

async fn users_delete_post(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<DeleteUserForm>,
) -> Result<Response, AppError> {
    if form.id == me.id {
        return Ok(redirect_users("delete_self"));
    }

    queries::delete_user(&state.db, form.id).await?;

    Ok(Redirect::to("/admin/users").into_response())
}

// ---------- draft translations (admin) ----------

#[derive(Deserialize)]
pub struct ReviewForm {
    pub hash: String,
}

async fn drafts_get(State(state): State<AppState>) -> Result<Markup, AppError> {
    let rows: Vec<DraftRow> = queries::draft_translations(&state.db)
        .await?
        .into_iter()
        .map(|item| {
            let chapter_href = page_href(&item.file_name);
            let (_, label) = index_position(&item.file_name);
            let edit_href = format!(
                "/book/translate/edit?hash={}&back={}",
                urlencoding::encode(&item.hash),
                urlencoding::encode(DRAFTS_PATH),
            );

            DraftRow {
                hash: item.hash,
                body: item.body,
                source: item.source,
                label,
                chapter_href,
                edit_href,
            }
        })
        .collect();

    Ok(views::drafts(&rows))
}

async fn drafts_review_post(
    State(state): State<AppState>,
    Form(form): Form<ReviewForm>,
) -> Result<Response, AppError> {
    queries::set_translation_status(&state.db, &form.hash, queries::STATUS_REVIEWED).await?;
    state.pages.invalidate_all();

    Ok(Redirect::to(DRAFTS_PATH).into_response())
}

// ---------- translate forms (admin) ----------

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

#[derive(Deserialize)]
pub struct StatusForm {
    pub hash: String,
    pub back: String,
    pub status: String,
}

async fn validate_back(db: &DatabaseConnection, back: &str) -> Result<Option<String>, AppError> {
    // The drafts page is a fixed, known address: no need to look at the database.
    if back == DRAFTS_PATH {
        return Ok(Some(back.to_string()));
    }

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

    let block = translatable_block(db, &query.hash).await?;

    let error = query.error.as_deref().map(error_message);

    let draft = queries::find_draft(db, &block).await?;
    let (body, note) = match &draft {
        Some(d) => {
            let percent = (d.score * 100.0).round() as u32;
            let note = DraftNote {
                old_source: d.old_source.clone(),
                percent_label: persian_digits(percent),
            };

            (d.body.as_str(), Some(note))
        }
        None => ("", None),
    };

    Ok(views::translate_form(
        FormMode::New,
        &block.source,
        body,
        &query.hash,
        &back,
        error,
        note,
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

    translatable_block(db, &form.hash).await?;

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
        Ok(_) => {
            state.pages.invalidate_all();
            Ok(Redirect::to(&back).into_response())
        }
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

    let block = translatable_block(db, &query.hash).await?;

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
        None,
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

    translatable_block(db, &form.hash).await?;

    let body = form.translate_box.trim();
    if body.is_empty() {
        return Ok(redirect_form_error("edit", &form.hash, &back, "empty"));
    }
    if body.len() > 100_000 {
        return Ok(redirect_form_error("edit", &form.hash, &back, "too_long"));
    }

    match queries::update_translation(db, &form.hash, body.to_string()).await {
        Ok(_) => {
            state.pages.invalidate_all();
            Ok(Redirect::to(&back).into_response())
        }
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
    state.pages.invalidate_all();

    Ok(Redirect::to(&back).into_response())
}

async fn translate_status_post(
    State(state): State<AppState>,
    Form(form): Form<StatusForm>,
) -> Result<Response, AppError> {
    let db = &state.db;

    let back = validate_back(db, &form.back)
        .await?
        .ok_or(AppError::NotFound)?;

    if form.status != queries::STATUS_DRAFT && form.status != queries::STATUS_REVIEWED {
        return Err(AppError::NotFound);
    }

    queries::set_translation_status(db, &form.hash, &form.status).await?;
    state.pages.invalidate_all();

    Ok(Redirect::to(&back).into_response())
}

// ---------- orphan translations (admin) ----------

#[derive(Deserialize)]
pub struct OrphanDeleteForm {
    pub hash: String,
}

async fn orphans_get(State(state): State<AppState>) -> Result<Markup, AppError> {
    let orphans = queries::orphan_translations(&state.db).await?;

    Ok(views::orphans(&orphans))
}

async fn orphans_delete_post(
    State(state): State<AppState>,
    Form(form): Form<OrphanDeleteForm>,
) -> Result<Response, AppError> {
    let db = &state.db;

    // Safety check: never delete a translation that is still in use.
    if queries::block_by_hash(db, &form.hash).await?.is_none() {
        queries::delete_translation(db, &form.hash).await?;
    }

    Ok(Redirect::to("/admin/orphans").into_response())
}

async fn orphans_delete_all_post(State(state): State<AppState>) -> Result<Response, AppError> {
    let db = &state.db;

    // The orphan list is computed again here, on the server, so only
    // translations that are really unused can be deleted.
    let hashes: Vec<String> = queries::orphan_translations(db)
        .await?
        .into_iter()
        .map(|orphan| orphan.hash)
        .collect();

    queries::delete_translations(db, hashes).await?;

    Ok(Redirect::to("/admin/orphans").into_response())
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
    use sea_orm::{DbErr, SqlErr};

    err.downcast_ref::<DbErr>()
        .and_then(DbErr::sql_err)
        .is_some_and(|e| matches!(e, SqlErr::UniqueConstraintViolation(_)))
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

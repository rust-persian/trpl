use axum::{
    Extension, Form,
    extract::{Query, State},
    response::{IntoResponse, Redirect, Response},
};
use book_core::BlockKind;
use maud::Html;
use sea_orm::DatabaseConnection;
use serde::Deserialize;

use super::{drafts::DRAFTS_PATH, text::persian_digits};
use crate::{
    auth::CurrentUser,
    error::AppError,
    queries,
    state::AppState,
    views::{self, DraftNote, FormMode, back_with_anchor},
};

/// A translation longer than this is refused.
const MAX_BODY_BYTES: usize = 100_000;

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

// ---------- shared helpers ----------

/// The address a form may return to: the drafts page, or a chapter of the
/// latest version. Anything else is refused (this stops open redirects).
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

pub(super) async fn valid_back(db: &DatabaseConnection, back: &str) -> Result<String, AppError> {
    validate_back(db, back).await?.ok_or(AppError::NotFound)
}

/// Redirects back to the page, scrolled to the block with this hash.
fn redirect_back(back: &str, hash: &str) -> Response {
    Redirect::to(&back_with_anchor(back, hash)).into_response()
}

/// The block of the latest version with this hash, if it can be translated.
pub(super) async fn translatable_block(
    db: &DatabaseConnection,
    hash: &str,
) -> Result<entity::blocks::Model, AppError> {
    let block = queries::block_by_hash(db, hash)
        .await?
        .ok_or(AppError::NotFound)?;

    if !BlockKind::from_name(&block.kind).is_translatable() {
        return Err(AppError::NotFound);
    }

    Ok(block)
}

/// Trims the text and checks its size. The error is a code for `error_message`.
pub(super) fn clean_body(raw: &str) -> Result<&str, &'static str> {
    let body = raw.trim();

    if body.is_empty() {
        Err("empty")
    } else if body.len() > MAX_BODY_BYTES {
        Err("too_long")
    } else if body.contains("<!-- block ") {
        // The publisher uses this line to separate blocks in the repository.
        Err("marker")
    } else if book_core::is_too_complex(body) {
        Err("too_complex")
    } else {
        Ok(body)
    }
}

pub(super) fn error_message(code: &str) -> &'static str {
    match code {
        "duplicate" => "این ترجمه قبلاً ثبت شده است.",
        "empty" => "متن ترجمه نمی‌تواند خالی باشد.",
        "too_long" => "متن ترجمه بیش از حد طولانی است.",
        "marker" => "متن نباید عبارت <!-- block داشته باشد.",
        "too_complex" => "ساختار متن بیش از حد پیچیده است (تودرتویی یا لینک‌های زیاد).",
        "same" => "این متن با ترجمه‌ی فعلی کتاب یکسان است.",
        "too_many" => {
            "تعداد پیشنهادهای در انتظار شما به حد مجاز رسیده است؛ \
             منتظر بازبینی بمانید یا چند پیشنهاد را پس بگیرید."
        }
        _ => "خطایی رخ داد. لطفاً دوباره تلاش کنید.",
    }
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

pub(super) fn is_unique_violation(err: &anyhow::Error) -> bool {
    use sea_orm::{DbErr, SqlErr};

    err.downcast_ref::<DbErr>()
        .and_then(DbErr::sql_err)
        .is_some_and(|e| matches!(e, SqlErr::UniqueConstraintViolation(_)))
}

// ---------- new translation ----------

pub async fn new_get(
    State(state): State<AppState>,
    Query(query): Query<TranslateQuery>,
) -> Result<Html, AppError> {
    let db = &state.db;

    let back = valid_back(db, &query.back).await?;
    let block = translatable_block(db, &query.hash).await?;
    let error = query.error.as_deref().map(error_message);

    let draft = queries::find_draft(db, &block).await?;

    let note = draft.as_ref().map(|d| {
        let percent = (d.score * 100.0).round() as u32;

        DraftNote {
            old_source: d.old_source.clone(),
            percent_label: persian_digits(u64::from(percent)),
        }
    });
    let body = draft.as_ref().map_or("", |d| d.body.as_str());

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

pub async fn new_post(
    State(state): State<AppState>,
    Form(form): Form<TranslateForm>,
) -> Result<Response, AppError> {
    let db = &state.db;

    let back = valid_back(db, &form.back).await?;

    translatable_block(db, &form.hash).await?;

    let body = match clean_body(&form.translate_box) {
        Ok(body) => body,
        Err(code) => return Ok(redirect_form_error("new", &form.hash, &back, code)),
    };

    if queries::translation_by_hash(db, &form.hash)
        .await?
        .is_some()
    {
        return Ok(redirect_form_error("new", &form.hash, &back, "duplicate"));
    }

    match queries::insert_translation(db, form.hash.clone(), body.to_string()).await {
        Ok(_) => {
            state.content_changed();
            Ok(redirect_back(&back, &form.hash))
        }
        // Two admins saved at the same moment: the database caught it.
        Err(e) if is_unique_violation(&e) => {
            Ok(redirect_form_error("new", &form.hash, &back, "duplicate"))
        }
        Err(e) => Err(AppError::Internal(e)),
    }
}

// ---------- edit translation ----------

pub async fn edit_get(
    State(state): State<AppState>,
    Query(query): Query<TranslateQuery>,
) -> Result<Html, AppError> {
    let db = &state.db;

    let back = valid_back(db, &query.back).await?;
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

pub async fn edit_post(
    State(state): State<AppState>,
    Form(form): Form<TranslateForm>,
) -> Result<Response, AppError> {
    let db = &state.db;

    let back = valid_back(db, &form.back).await?;

    translatable_block(db, &form.hash).await?;

    let body = match clean_body(&form.translate_box) {
        Ok(body) => body,
        Err(code) => return Ok(redirect_form_error("edit", &form.hash, &back, code)),
    };

    queries::update_translation(db, &form.hash, body.to_string()).await?;
    state.content_changed();

    Ok(redirect_back(&back, &form.hash))
}

// ---------- delete and status ----------

pub async fn delete(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<DeleteForm>,
) -> Result<Response, AppError> {
    let db = &state.db;

    let back = valid_back(db, &form.back).await?;

    queries::delete_translation_as_staff(db, me.id, &form.hash).await?;
    state.content_changed();

    Ok(redirect_back(&back, &form.hash))
}

pub async fn status(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<StatusForm>,
) -> Result<Response, AppError> {
    let db = &state.db;

    let back = valid_back(db, &form.back).await?;

    if form.status != queries::STATUS_DRAFT && form.status != queries::STATUS_REVIEWED {
        return Err(AppError::NotFound);
    }

    // "Reviewed" is recorded with the name of the person who clicked.
    queries::set_status_as_staff(db, me.id, &form.hash, &form.status).await?;
    state.content_changed();

    Ok(redirect_back(&back, &form.hash))
}

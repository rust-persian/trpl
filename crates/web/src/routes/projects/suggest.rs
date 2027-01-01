//! A contributor suggests an edit of an existing project. Nothing here
//! changes the project itself: the text waits for a review.

use axum::{
    Extension, Form, Json,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
};
use maud::Html;

use super::{
    ChapterInfo, IdQuery, SaveReply, is_unique_violation, load_chapters, read_form, to_options,
    validate, wants_json,
};
use crate::{
    auth::CurrentUser,
    error::AppError,
    queries,
    state::AppState,
    views::{self, ProjectFormData},
};

/// How many project suggestions one person may keep waiting.
const MAX_PENDING_PER_USER: u64 = 10;

const UNCHANGED: &str = "این متن با پروژه‌ی فعلی تفاوتی ندارد.";
const TOO_MANY: &str = "تعداد پیشنهادهای پروژه‌ی در انتظار شما به حد مجاز رسیده است؛ منتظر بازبینی بمانید یا چند پیشنهاد را پس بگیرید.";
const DUPLICATE: &str = "همزمان دو بار ارسال شد. صفحه را تازه کنید و دوباره تلاش کنید.";

/// A failed save: JSON for `project-form.js`, or the form again with
/// everything the contributor typed (a long text is never lost).
fn suggest_error(
    json: bool,
    data: &ProjectFormData,
    chapters: &[ChapterInfo],
    message: &str,
) -> Response {
    if json {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(SaveReply {
                ok: false,
                id: None,
                error: Some(message.to_string()),
            }),
        )
            .into_response();
    }

    (
        StatusCode::UNPROCESSABLE_ENTITY,
        views::suggest_project_form(data, &to_options(chapters), Some(message), false),
    )
        .into_response()
}

pub async fn form_get(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Query(query): Query<IdQuery>,
) -> Result<Html, AppError> {
    let db = &state.db;

    // A draft is edited by staff in the admin pages only.
    let project = queries::project_by_id(db, query.id)
        .await?
        .filter(|project| project.published)
        .ok_or(AppError::NotFound)?;
    let chapters = load_chapters(db).await?;

    // The form starts with your own waiting suggestion, else the live project.
    let data = match queries::pending_project_suggestion_of(db, me.id, project.id).await? {
        Some(own) => ProjectFormData {
            id: Some(project.id),
            slug: project.slug,
            title: own.title,
            summary: own.summary,
            difficulty: own.difficulty,
            prerequisites: own.prerequisites.lines().map(str::to_string).collect(),
            crates: own.crates,
            body: own.body,
        },
        None => ProjectFormData {
            id: Some(project.id),
            slug: project.slug,
            title: project.title,
            summary: project.summary,
            difficulty: project.difficulty,
            prerequisites: project.prerequisites.lines().map(str::to_string).collect(),
            crates: project.crates,
            body: project.body,
        },
    };

    Ok(views::suggest_project_form(
        &data,
        &to_options(&chapters),
        None,
        query.saved.is_some(),
    ))
}

pub async fn form_post(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    headers: HeaderMap,
    Form(pairs): Form<Vec<(String, String)>>,
) -> Result<Response, AppError> {
    let db = &state.db;
    let json = wants_json(&headers);
    let data = read_form(&pairs);
    let id = data.id.ok_or(AppError::NotFound)?;

    let project = queries::project_by_id(db, id)
        .await?
        .filter(|project| project.published)
        .ok_or(AppError::NotFound)?;
    let chapters = load_chapters(db).await?;

    // The address (slug) never changes through a suggestion.
    let data = ProjectFormData {
        slug: project.slug.clone(),
        ..data
    };

    let input = match validate(&data, &chapters) {
        Ok(input) => input,
        Err(message) => return Ok(suggest_error(json, &data, &chapters, message)),
    };

    let unchanged = input.title == project.title
        && input.summary == project.summary
        && input.difficulty == project.difficulty
        && input.prerequisites == project.prerequisites
        && input.crates == project.crates
        && input.body == project.body;

    if unchanged {
        return Ok(suggest_error(json, &data, &chapters, UNCHANGED));
    }

    // Replacing your own waiting suggestion is always allowed; a new one
    // counts against the limit.
    let has_pending = queries::pending_project_suggestion_of(db, me.id, project.id)
        .await?
        .is_some();

    if !has_pending
        && queries::count_pending_project_suggestions_of(db, me.id).await? >= MAX_PENDING_PER_USER
    {
        return Ok(suggest_error(json, &data, &chapters, TOO_MANY));
    }

    match queries::save_project_suggestion(db, me.id, project.id, &input).await {
        Ok(_) if json => Ok(Json(SaveReply {
            ok: true,
            // No id: the form must stay a "suggest" form (see `becomeEditForm`).
            id: None,
            error: None,
        })
        .into_response()),
        Ok(_) => Ok(
            Redirect::to(&format!("/suggest/project?id={}&saved=1", project.id)).into_response(),
        ),
        // Two clicks at the same moment: the database caught the second one.
        Err(e) if is_unique_violation(&e) => Ok(suggest_error(json, &data, &chapters, DUPLICATE)),
        Err(e) => Err(AppError::Internal(e)),
    }
}

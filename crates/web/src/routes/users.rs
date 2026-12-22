use axum::{
    Extension, Form,
    extract::{Query, State},
    response::{IntoResponse, Redirect, Response},
};
use maud::Html;
use serde::Deserialize;

use crate::{
    auth::{self, CurrentUser, MAX_PASSWORD_LEN, MIN_PASSWORD_LEN},
    error::AppError,
    queries,
    state::AppState,
    views::{self, UserRow},
};

#[derive(Deserialize)]
pub struct AdminQuery {
    pub error: Option<String>,
}

#[derive(Deserialize)]
pub struct NewUserForm {
    pub email: String,
    pub password: String,
    /// A checkbox: present ("on") when checked, missing otherwise.
    /// Checked = admin, unchecked = contributor. The owner is never made here.
    pub is_admin: Option<String>,
}

#[derive(Deserialize)]
pub struct DeleteUserForm {
    pub id: i32,
}

fn error_message(code: &str) -> &'static str {
    match code {
        "invalid_email" => "ایمیل معتبر نیست.",
        "weak_password" => "رمز عبور باید حداقل ۱۲ کاراکتر باشد.",
        "long_password" => "رمز عبور نباید بیشتر از ۱۰۲۴ کاراکتر باشد.",
        "duplicate" => "این ایمیل قبلاً ثبت شده است.",
        "delete_self" => "نمی‌توانید حساب خودتان را حذف کنید.",
        "delete_owner" => "حساب مالک را نمی‌توان حذف کرد.",
        _ => "خطایی رخ داد. لطفاً دوباره تلاش کنید.",
    }
}

fn redirect_with_error(code: &str) -> Response {
    Redirect::to(&format!("/admin/users?error={code}")).into_response()
}

pub async fn list(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Query(query): Query<AdminQuery>,
) -> Result<Html, AppError> {
    let rows: Vec<UserRow> = queries::list_users(&state.db)
        .await?
        .into_iter()
        .map(|user| UserRow {
            id: user.id,
            is_self: user.id == me.id,
            email: user.email,
            role: user.role,
            created_at: user
                .created_at
                .to_utc()
                .format("%d/%m/%Y - %H:%M")
                .to_string(),
        })
        .collect();

    let error = query.error.as_deref().map(error_message);

    Ok(views::users(&rows, error))
}

pub async fn create(
    State(state): State<AppState>,
    Form(form): Form<NewUserForm>,
) -> Result<Response, AppError> {
    let db = &state.db;
    let email = form.email.trim().to_lowercase();

    if !email.contains('@') || email.len() > 254 {
        return Ok(redirect_with_error("invalid_email"));
    }

    let length = form.password.chars().count();

    if length < MIN_PASSWORD_LEN {
        return Ok(redirect_with_error("weak_password"));
    }

    if length > MAX_PASSWORD_LEN {
        return Ok(redirect_with_error("long_password"));
    }

    if queries::user_by_email(db, &email).await?.is_some() {
        return Ok(redirect_with_error("duplicate"));
    }

    let role = if form.is_admin.is_some() {
        queries::ROLE_ADMIN
    } else {
        queries::ROLE_CONTRIBUTOR
    };
    let hash = auth::hash_password(form.password).await?;
    queries::create_user(db, email, hash, role).await?;

    Ok(Redirect::to("/admin/users").into_response())
}

pub async fn delete(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<DeleteUserForm>,
) -> Result<Response, AppError> {
    if form.id == me.id {
        return Ok(redirect_with_error("delete_self"));
    }

    let Some(target) = queries::user_by_id(&state.db, form.id).await? else {
        return Ok(Redirect::to("/admin/users").into_response());
    };

    if target.role == queries::ROLE_OWNER {
        return Ok(redirect_with_error("delete_owner"));
    }

    queries::delete_user(&state.db, form.id).await?;

    Ok(Redirect::to("/admin/users").into_response())
}

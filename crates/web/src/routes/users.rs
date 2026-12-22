use std::collections::HashMap;

use axum::{
    Extension, Form,
    extract::{Query, State},
    response::{IntoResponse, Redirect, Response},
};
use maud::Html;
use sea_orm::{TransactionTrait, prelude::DateTimeWithTimeZone};
use serde::Deserialize;

use crate::{
    auth::CurrentUser,
    error::AppError,
    queries,
    state::AppState,
    views::{self, AuditRow, UserRow},
};

/// The roles the owner can give. "owner" is not here on purpose:
/// nobody can become (or stop being) the owner from this page.
const ASSIGNABLE_ROLES: [&str; 3] = [
    queries::ROLE_ADMIN,
    queries::ROLE_CONTRIBUTOR,
    queries::ROLE_BLOCKED,
];

#[derive(Deserialize)]
pub struct AdminQuery {
    pub error: Option<String>,
}

#[derive(Deserialize)]
pub struct RoleForm {
    pub id: i32,
    pub role: String,
}

#[derive(Deserialize)]
pub struct DeleteUserForm {
    pub id: i32,
}

fn error_message(code: &str) -> &'static str {
    match code {
        "bad_role" => "نقش نامعتبر است.",
        "role_self" => "نمی‌توانید نقش خودتان را عوض کنید.",
        "role_owner" => "نقش مالک قابل تغییر نیست.",
        "delete_self" => "نمی‌توانید حساب خودتان را حذف کنید.",
        "delete_owner" => "حساب مالک را نمی‌توان حذف کرد.",
        _ => "خطایی رخ داد. لطفاً دوباره تلاش کنید.",
    }
}

fn redirect_with_error(code: &str) -> Response {
    Redirect::to(&format!("/admin/users?error={code}")).into_response()
}

fn format_time(time: &DateTimeWithTimeZone) -> String {
    time.to_utc().format("%d/%m/%Y - %H:%M").to_string()
}

pub async fn list(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Query(query): Query<AdminQuery>,
) -> Result<Html, AppError> {
    let users = queries::list_users(&state.db).await?;

    // id -> name, to show who did what in the log.
    let names: HashMap<i32, String> = users
        .iter()
        .map(|user| (user.id, queries::display_name(user)))
        .collect();

    let audit: Vec<AuditRow> = queries::recent_audit(&state.db, 30)
        .await?
        .into_iter()
        .map(|line| AuditRow {
            when: format_time(&line.created_at),
            who: line
                .actor_id
                .and_then(|id| names.get(&id).cloned())
                .unwrap_or_else(|| "—".to_string()),
            action: line.action,
            detail: line.detail,
        })
        .collect();

    let rows: Vec<UserRow> = users
        .into_iter()
        .map(|user| UserRow {
            id: user.id,
            is_self: user.id == me.id,
            email: user.email,
            github_login: user.github_login,
            role: user.role,
            created_at: format_time(&user.created_at),
        })
        .collect();

    let error = query.error.as_deref().map(error_message);

    Ok(views::users(&rows, &audit, error))
}

pub async fn change_role(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<RoleForm>,
) -> Result<Response, AppError> {
    let role = form.role.as_str();

    if !ASSIGNABLE_ROLES.contains(&role) {
        return Ok(redirect_with_error("bad_role"));
    }

    if form.id == me.id {
        return Ok(redirect_with_error("role_self"));
    }

    let Some(target) = queries::user_by_id(&state.db, form.id).await? else {
        return Ok(Redirect::to("/admin/users").into_response());
    };

    if target.role == queries::ROLE_OWNER {
        return Ok(redirect_with_error("role_owner"));
    }

    if target.role == role {
        return Ok(Redirect::to("/admin/users").into_response());
    }

    let detail = format!(
        "{}: {} → {}",
        queries::display_name(&target),
        target.role,
        role
    );

    // The change, the log line and (for a block) the end of all sessions
    // are one unit: if anything fails, nothing is saved.
    let txn = state.db.begin().await?;

    queries::set_user_role(&txn, target.id, role).await?;

    if role == queries::ROLE_BLOCKED {
        queries::delete_sessions_of(&txn, target.id).await?;
    }

    queries::log_action(
        &txn,
        Some(me.id),
        "user.role_changed",
        "user",
        &target.id.to_string(),
        &detail,
    )
    .await?;

    txn.commit().await?;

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

    let detail = format!("{} ({})", queries::display_name(&target), target.role);

    let txn = state.db.begin().await?;

    queries::delete_user(&txn, target.id).await?;
    queries::log_action(
        &txn,
        Some(me.id),
        "user.deleted",
        "user",
        &target.id.to_string(),
        &detail,
    )
    .await?;

    txn.commit().await?;

    Ok(Redirect::to("/admin/users").into_response())
}

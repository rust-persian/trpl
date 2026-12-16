use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,
    #[error("database error: {0}")]
    Database(#[from] sea_orm::DbErr),
    #[error("internal server error: {0}")]
    Internal(#[from] anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "صفحه موردنظر پیدا نشد!").into_response(),
            AppError::Database(e) => {
                tracing::error!("database error: {e:#}");
                (StatusCode::INTERNAL_SERVER_ERROR, "خطای داخلی سرور!").into_response()
            }
            AppError::Internal(e) => {
                tracing::error!("internal error: {e:#}");
                (StatusCode::INTERNAL_SERVER_ERROR, "خطای داخلی سرور!").into_response()
            }
        }
    }
}

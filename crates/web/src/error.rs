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
                // The message stays the same and the details are a field, so
                // equal errors are easy to find in the logs.
                let cause: &(dyn std::error::Error + 'static) = &e;
                tracing::error!(error = cause, "database error");
                (StatusCode::INTERNAL_SERVER_ERROR, "خطای داخلی سرور!").into_response()
            }
            AppError::Internal(e) => {
                let cause: &(dyn std::error::Error + 'static) = e.as_ref();
                tracing::error!(error = cause, "internal error");
                (StatusCode::INTERNAL_SERVER_ERROR, "خطای داخلی سرور!").into_response()
            }
        }
    }
}

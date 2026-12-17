use std::sync::LazyLock;

use ammonia::Builder;
use axum::{
    extract::{Request, State},
    http::{Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use subtle::ConstantTimeEq;

use crate::state::AppState;

/// remove <script>، onclick=، JavaScript and so on.
static SANITIZER: LazyLock<Builder<'static>> = LazyLock::new(|| {
    let mut builder = Builder::default();
    builder
        .add_tags(["section"])
        .add_generic_attributes(["class", "id", "dir"]);
    builder
});

pub fn sanitize_html(html: &str) -> String {
    SANITIZER.clean(html).to_string()
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        [(
            header::WWW_AUTHENTICATE,
            "Basic realm=\"translate\", charset=\"UTF-8\"",
        )],
        "برای ثبت یا ویرایش ترجمه باید وارد شوید.",
    )
        .into_response()
}

pub async fn require_admin(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let authorized = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Basic "))
        .and_then(|encoded| STANDARD.decode(encoded).ok())
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|credentials| {
            credentials
                .split_once(':')
                .map(|(_, password)| password.to_string())
        })
        .is_some_and(|password| {
            bool::from(password.as_bytes().ct_eq(state.admin_password.as_bytes()))
        });

    if authorized {
        next.run(request).await
    } else {
        unauthorized()
    }
}

/// CSRF
pub async fn check_origin(request: Request, next: Next) -> Response {
    if request.method() == Method::POST {
        let host = request
            .headers()
            .get(header::HOST)
            .and_then(|value| value.to_str().ok());

        let origin_host = request
            .headers()
            .get(header::ORIGIN)
            .and_then(|value| value.to_str().ok())
            .and_then(|origin| origin.split_once("://"))
            .map(|(_, host)| host);

        if host.is_none() || host != origin_host {
            return (StatusCode::FORBIDDEN, "درخواست نامعتبر است.").into_response();
        }
    }

    next.run(request).await
}

use std::sync::LazyLock;

use ammonia::Builder;
use axum::{
    extract::Request,
    http::{Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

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

//! `/robots.txt` and `/sitemap.xml`: how search engines find the pages.

use axum::{
    body::Bytes,
    extract::State,
    http::header,
    response::{IntoResponse, Response},
};
use book_core::split_blocks;

use super::{cache::CachedPage, projects::paginate, reader::is_indexable, text::page_href};
use crate::{error::AppError, queries, state::AppState, views};

const SITEMAP_CACHE_KEY: &str = "seo:sitemap";

/// Private pages are blocked, so crawlers spend their time on the book.
pub async fn robots() -> Response {
    let mut text = String::from(
        "User-agent: *\n\
         Disallow: /admin\n\
         Disallow: /login\n\
         Disallow: /account\n\
         Disallow: /auth\n\
         Disallow: /suggest\n\
         Disallow: /book/translate/\n",
    );

    if let Some(url) = views::absolute_url("/sitemap.xml") {
        text.push_str(&format!("\nSitemap: {url}\n"));
    }

    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], text).into_response()
}

/// The list of every page that should be found. A sitemap needs full
/// addresses, so without `PUBLIC_URL` it does not exist.
pub async fn sitemap(State(state): State<AppState>) -> Result<Response, AppError> {
    if views::site_url().is_none() {
        return Err(AppError::NotFound);
    }

    // It reads many rows, so it shares the short-lived page cache.
    let xml = match state.pages.get(SITEMAP_CACHE_KEY).await {
        Some(page) => page.body,
        None => {
            let xml = Bytes::from(render_sitemap(&state).await?);
            state
                .pages
                .insert(SITEMAP_CACHE_KEY.to_string(), CachedPage::new(xml.clone()))
                .await;
            xml
        }
    };

    Ok((
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        xml,
    )
        .into_response())
}

async fn render_sitemap(state: &AppState) -> Result<String, AppError> {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );

    push_url(&mut xml, "/", None);
    push_url(&mut xml, "/projects", None);

    if let Some(version) = queries::latest_version(&state.db).await? {
        let counts = queries::translation_counts(&state.db, version.id).await?;

        for chapter in queries::chapters_of(&state.db, version.id).await? {
            let count = counts.get(&chapter.id).copied().unwrap_or_default();

            if is_indexable(count.translated, count.total) {
                push_url(&mut xml, &page_href(&chapter.file_name), None);
            }
        }
    }

    for project in queries::list_published_projects(&state.db).await? {
        let changed = project.updated_at.format("%Y-%m-%d").to_string();
        let pages = paginate(split_blocks(&project.body)).len().max(1);
        let base = format!("/projects/{}", project.slug);

        push_url(&mut xml, &base, Some(&changed));

        for page in 2..=pages {
            push_url(&mut xml, &format!("{base}?page={page}"), Some(&changed));
        }
    }

    xml.push_str("</urlset>\n");

    Ok(xml)
}

/// The paths are made of checked file names and slugs, so they need no
/// XML escaping.
fn push_url(xml: &mut String, path: &str, last_modified: Option<&str>) {
    let Some(url) = views::absolute_url(path) else {
        return;
    };

    xml.push_str("<url><loc>");
    xml.push_str(&url);
    xml.push_str("</loc>");

    if let Some(date) = last_modified {
        xml.push_str("<lastmod>");
        xml.push_str(date);
        xml.push_str("</lastmod>");
    }

    xml.push_str("</url>\n");
}

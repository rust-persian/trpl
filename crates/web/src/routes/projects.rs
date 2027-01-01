//! The projects section:
//! - public: the card list (`/projects`) and one project (`/projects/{slug}`),
//! - admin: list, create, edit, delete and the live preview.

use std::collections::HashSet;

use anyhow::Context;
use axum::{
    Extension, Form, Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
};
use book_core::{
    Block, BlockKind, link_definitions, render_html,
    search::{code_text, plain_text},
    split_blocks,
};
use maud::{Html, html};
use sea_orm::{DatabaseConnection, TransactionTrait};
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;

use super::{
    cache::cached_page_for,
    outline::register_heading,
    reader::{viewer_of, with_id},
    search::{Entry, Text},
    text::{heading_text, index_position, page_href, persian_digits},
};
use crate::{
    auth::CurrentUser,
    error::AppError,
    queries, security,
    state::AppState,
    views::{
        self, AdminProjectRow, ChapterOption, Contributor, CrateInfo, OutlineItem, PrereqLink,
        ProjectCard, ProjectFormData, ProjectPage, Viewer,
    },
};

/// A contributor suggests an edit of a project (a child module, so it can
/// use the helpers of this file).
pub(super) mod suggest;

/// A project text longer than this is refused.
const MAX_BODY_BYTES: usize = 200_000;

/// At most this many external crates per project.
const MAX_CRATES: usize = 15;

/// The word of the comment `<!-- pagebreak -->`: where an admin writes it,
/// a new page starts. The editor has a button that inserts it.
const PAGE_BREAK: &str = "pagebreak";

const TOO_COMPLEX: &str = "ساختار متن بیش از حد پیچیده است (تودرتویی یا لینک‌های زیاد).";

/// How many previews are rendered at the same time. The others wait, so the
/// preview can never take all CPU cores from the readers.
static PREVIEW_SLOTS: Semaphore = Semaphore::const_new(2);

const SLUG_TAKEN: &str = "این نشانی (slug) قبلاً برای پروژه‌ی دیگری استفاده شده است.";

const CRATES_FORMAT: &str = "فهرست crate ها باید در هر خط به شکل «نام|نسخه|دلیل» باشد (نسخه و دلیل اختیاری‌اند). نام فقط حروف کوچک انگلیسی، عدد، - و _ دارد و حداکثر ۱۵ crate مجاز است.";

#[derive(Deserialize)]
pub struct PageQuery {
    pub page: Option<usize>,
}

#[derive(Deserialize)]
pub struct IdQuery {
    pub id: i32,
    /// `1` right after a save that came from a normal (no-JavaScript) form post.
    pub saved: Option<String>,
}

#[derive(Deserialize)]
pub struct DeleteForm {
    pub id: i32,
}

#[derive(Deserialize)]
pub struct VisibilityForm {
    pub id: i32,
    /// `true` publishes, `false` turns the project back into a draft.
    pub published: bool,
}

#[derive(Deserialize)]
pub struct PreviewForm {
    pub body: String,
    /// The page that the preview shows. Missing means the first one.
    pub page: Option<usize>,
}

/// One page of the preview, for `project-form.js`.
#[derive(Serialize)]
pub struct PreviewReply {
    /// The blocks of this page, as HTML.
    content: String,
    /// The page numbers, as HTML. Empty when there is only one page.
    pager: String,
    /// For example «صفحه‌ی ۲ از ۳».
    label: String,
    /// The page that was really rendered: the text may have become shorter.
    page: usize,
}

impl PreviewReply {
    /// A message instead of the text (empty or too long).
    fn message(content: Html) -> Self {
        Self {
            content: content.into_string(),
            pager: String::new(),
            label: String::new(),
            page: 1,
        }
    }
}

/// The answer of a save that was sent by `project-form.js`.
#[derive(Serialize)]
struct SaveReply {
    ok: bool,
    id: Option<i32>,
    error: Option<String>,
}

// ---------- small helpers ----------

/// Lowercase English letters, digits and `-`, at most 60 characters.
fn is_valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 60
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// A crate name as crates.io accepts it (simplified): letters, digits, `-`, `_`.
fn is_valid_crate_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// A version such as `0.5`, `1.0.2` or `1.0.0-rc.1`. Empty is allowed.
fn is_valid_version(version: &str) -> bool {
    version.len() <= 30
        && version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))
}

/// Reads the stored crate lines (`name|version|reason`) into `CrateInfo`.
/// A broken line (it should not exist, `validate` checks them) is skipped.
fn parse_crates(text: &str) -> Vec<CrateInfo> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(|line| {
            let mut parts = line.splitn(3, '|');
            let name = parts.next()?.trim();
            let version = parts.next().unwrap_or_default().trim();
            let reason = parts.next().unwrap_or_default().trim();

            is_valid_crate_name(name).then(|| CrateInfo {
                name: name.to_string(),
                version: version.to_string(),
                reason: reason.to_string(),
            })
        })
        .collect()
}

/// Checks every line of the crates field and returns the cleaned text.
fn clean_crates(raw: &str) -> Result<String, &'static str> {
    let mut lines: Vec<String> = Vec::new();

    for line in raw.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let mut parts = line.splitn(3, '|');
        let name = parts.next().unwrap_or_default().trim();
        let version = parts.next().unwrap_or_default().trim();
        let reason = parts.next().unwrap_or_default().trim();

        if !is_valid_crate_name(name) || !is_valid_version(version) {
            return Err(CRATES_FORMAT);
        }

        if reason.chars().count() > 200 {
            return Err("دلیل استفاده از هر crate باید حداکثر ۲۰۰ کاراکتر باشد.");
        }

        lines.push(format!("{name}|{version}|{reason}"));
    }

    if lines.len() > MAX_CRATES {
        return Err(CRATES_FORMAT);
    }

    Ok(lines.join("\n"))
}

fn is_unique_violation(err: &anyhow::Error) -> bool {
    use sea_orm::{DbErr, SqlErr};

    err.downcast_ref::<DbErr>()
        .and_then(DbErr::sql_err)
        .is_some_and(|e| matches!(e, SqlErr::UniqueConstraintViolation(_)))
}

/// Did the request come from `project-form.js` (it wants JSON back)?
fn wants_json(headers: &HeaderMap) -> bool {
    headers
        .get("x-requested-with")
        .and_then(|value| value.to_str().ok())
        == Some("fetch")
}

/// A chapter of the latest version of the book, ready to be linked.
struct ChapterInfo {
    file_name: String,
    href: String,
    label: String,
    title: String,
    translated: bool,
}

/// All chapters of the latest version, in book order, with their titles.
async fn load_chapters(db: &DatabaseConnection) -> Result<Vec<ChapterInfo>, AppError> {
    let Some(version) = queries::latest_version(db).await? else {
        return Ok(Vec::new());
    };

    let chapters = queries::chapters_of(db, version.id).await?;
    let chapter_ids: Vec<i32> = chapters.iter().map(|c| c.id).collect();
    let headings = queries::first_headings(db, chapter_ids).await?;
    let hashes: Vec<String> = headings.values().map(|b| b.hash.clone()).collect();
    let translations = queries::translations_for(db, hashes).await?;

    let infos = chapters
        .iter()
        .map(|chapter| {
            let heading = headings.get(&chapter.id);
            let translation = heading.and_then(|h| translations.get(&h.hash));
            let title = match (translation, heading) {
                (Some((body, _status)), _) => heading_text(body),
                (None, Some(h)) => heading_text(&h.source),
                (None, None) => chapter.file_name.clone(),
            };
            let (_, label) = index_position(&chapter.file_name);

            ChapterInfo {
                file_name: chapter.file_name.clone(),
                href: page_href(&chapter.file_name),
                label,
                title,
                translated: translation.is_some(),
            }
        })
        .collect();

    Ok(infos)
}

/// Turns the stored prerequisite lines into links. A chapter that no longer
/// exists in the latest version is skipped.
fn prereq_links(prerequisites: &str, chapters: &[ChapterInfo]) -> Vec<PrereqLink> {
    prerequisites
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(|name| chapters.iter().find(|c| c.file_name == name))
        .map(|c| PrereqLink {
            href: c.href.clone(),
            label: c.label.clone(),
            title: c.title.clone(),
            translated: c.translated,
        })
        .collect()
}

fn to_options(chapters: &[ChapterInfo]) -> Vec<ChapterOption> {
    chapters
        .iter()
        .map(|c| ChapterOption {
            file_name: c.file_name.clone(),
            label: c.label.clone(),
            title: c.title.clone(),
            translated: c.translated,
        })
        .collect()
}

// ---------- public: the card list ----------

pub async fn index(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let viewer = viewer_of(&state.db, &headers).await?;

    cached_page_for(
        &state,
        viewer,
        "projects:index",
        render_index(&state.db, viewer),
    )
    .await
}

async fn render_index(db: &DatabaseConnection, viewer: Viewer) -> Result<Html, AppError> {
    // Staff also see the drafts. Every kind of viewer has its own cache.
    let mut projects = if viewer.is_staff() {
        queries::list_projects(db).await?
    } else {
        queries::list_published_projects(db).await?
    };

    // Easy first, then medium, then hard. Inside a level: oldest first.
    projects.sort_by_key(|p| (queries::difficulty_rank(&p.difficulty), p.id));

    let chapters = load_chapters(db).await?;

    let cards: Vec<ProjectCard> = projects
        .into_iter()
        .map(|p| ProjectCard {
            prerequisites: prereq_links(&p.prerequisites, &chapters),
            crates: parse_crates(&p.crates),
            slug: p.slug,
            title: p.title,
            summary: p.summary,
            difficulty: p.difficulty,
            draft: !p.published,
        })
        .collect();

    let contributors: Vec<Contributor> = queries::project_contributors(db)
        .await?
        .iter()
        .filter_map(Contributor::from_user)
        .collect();

    Ok(views::projects_index(&cards, &contributors, viewer))
}

// ---------- public: one project ----------

pub async fn show(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(query): Query<PageQuery>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    // Cheap check first: a made-up address never reaches the database.
    if !is_valid_slug(&slug) {
        return Err(AppError::NotFound);
    }

    let page = query.page.unwrap_or(1).max(1);
    let viewer = viewer_of(&state.db, &headers).await?;
    let name = format!("project:{slug}:{page}");

    cached_page_for(
        &state,
        viewer,
        &name,
        render_project(&state.db, &slug, page, viewer),
    )
    .await
}

/// The text inside a block that is only an HTML comment (`<!-- text -->`).
fn comment_text(block: &Block) -> Option<&str> {
    if !matches!(block.kind(), BlockKind::Html) {
        return None;
    }

    block
        .source()
        .trim()
        .strip_prefix("<!--")?
        .strip_suffix("-->")
        .map(str::trim)
}

/// Cuts the blocks into pages. Only the admin decides where: a new page starts
/// at every `<!-- pagebreak -->` line, and nowhere else.
///
/// The line itself is not part of any page. A page with nothing to see (two
/// breaks in a row, a break at the very start or end) is left out.
pub(super) fn paginate(blocks: Vec<Block>) -> Vec<Vec<Block>> {
    let mut pages: Vec<Vec<Block>> = Vec::new();
    let mut current: Vec<Block> = Vec::new();

    for block in blocks {
        if comment_text(&block) == Some(PAGE_BREAK) {
            pages.push(std::mem::take(&mut current));
        } else {
            current.push(block);
        }
    }

    pages.push(current);

    // Comments are invisible, so a page of only comments would look empty.
    pages.retain(|page| page.iter().any(|block| comment_text(block).is_none()));

    pages
}

/// One block to HTML. A code block is wrapped in `<details>`, so it stays
/// closed until the reader decides to open it.
/// The live preview of the admin uses this too, so it looks the same.
fn render_project_block(block: &Block, link_defs: &str) -> String {
    let html = render_html(block.kind(), block.source(), link_defs);

    if html.is_empty() {
        return html;
    }

    match block.kind() {
        // `code_html` already escapes the code, so no sanitizing is needed.
        BlockKind::Code => format!(
            "<details class=\"project-code\">\
             <summary>\
             <span class=\"code-reveal-title\">ضد copy/paste و تنبلی ؛ خودتان تایپ کنید!</span>\
             <span class=\"code-reveal-hint\">مطالب اطراف کد را بادقت بخوانید و بعد کد را ببینید</span>\
             </summary>{html}</details>"
        ),
        _ => {
            let html = security::sanitize_html(&html);

            if views::has_label(&html) {
                format!("<div class=\"has-label\">{html}</div>")
            } else {
                html
            }
        }
    }
}

/// The first and the last line (counted from 0) of every block in `text`.
/// The blocks must be in the order of the text, as `split_blocks` returns them.
///
/// Lines are used instead of byte positions, because the browser counts a
/// Persian letter differently from Rust, but both count lines the same way.
fn line_ranges(text: &str, blocks: &[Block]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::with_capacity(blocks.len());
    // How far the text is already searched, and the line number at that point.
    let mut offset = 0;
    let mut line = 0;

    for block in blocks {
        let source = block.source();

        let Some(found) = text[offset..].find(source) else {
            ranges.push((line, line));
            continue;
        };

        let start = offset + found;
        let end = start + source.len();
        let first = line + text[offset..start].matches('\n').count();
        let last = first + source.matches('\n').count();

        ranges.push((first, last));
        offset = end;
        line = last;
    }

    ranges
}

/// A block of the preview: the same HTML as the public page, inside a wrapper
/// that remembers where its Markdown is. `project-form.js` uses that to jump
/// from the preview to the editor.
fn render_preview_block(block: &Block, link_defs: &str, (first, last): (usize, usize)) -> String {
    let html = render_project_block(block, link_defs);

    // Nothing to see (for example a comment), so no button either.
    if html.trim().is_empty() {
        return String::new();
    }

    let markers = views::marker_classes(&html);

    format!(
        "<div class=\"preview-block {markers}\" data-line=\"{first}\" data-last-line=\"{last}\">{html}</div>"
    )
}

async fn render_project(
    db: &DatabaseConnection,
    slug: &str,
    page: usize,
    viewer: Viewer,
) -> Result<Html, AppError> {
    // For a reader a draft is the same as a page that does not exist.
    let project = queries::project_by_slug(db, slug)
        .await?
        .filter(|project| project.published || viewer.is_staff())
        .ok_or(AppError::NotFound)?;
    let chapters = load_chapters(db).await?;
    let prerequisites = prereq_links(&project.prerequisites, &chapters);
    let crates = parse_crates(&project.crates);

    let link_defs = link_definitions(&project.body);
    let pages = paginate(split_blocks(&project.body));
    let total_pages = pages.len().max(1);

    if page > total_pages {
        return Err(AppError::NotFound);
    }

    let (blocks, outline) = render_pages(&pages, page, &project.slug, &link_defs);

    let page_label = views::page_label(page, total_pages);

    Ok(views::project_page(
        &ProjectPage {
            id: project.id,
            slug: &project.slug,
            title: &project.title,
            summary: &project.summary,
            difficulty: &project.difficulty,
            prerequisites: &prerequisites,
            crates: &crates,
            blocks: &blocks,
            outline: &outline,
            page,
            total_pages,
            page_label: &page_label,
            draft: !project.published,
        },
        viewer,
    ))
}

/// The HTML of the blocks of page `current`, and the headings of all pages.
///
/// From the other pages only the headings are rendered. All pages share one
/// set of used ids, so an `id` is the same whichever page is open.
fn render_pages(
    pages: &[Vec<Block>],
    current: usize,
    slug: &str,
    link_defs: &str,
) -> (Vec<String>, Vec<OutlineItem>) {
    let mut used = HashSet::new();
    let mut blocks = Vec::new();
    let mut outline = Vec::new();

    for (number, page_blocks) in (1..).zip(pages) {
        let is_current = number == current;

        for (index, block) in page_blocks.iter().enumerate() {
            let is_heading = matches!(block.kind(), BlockKind::Heading);

            if !is_current && !is_heading {
                continue;
            }

            let mut html = render_project_block(block, link_defs);

            if is_heading && let Some(heading) = register_heading(&mut html, &mut used) {
                let (href, other_page) = if is_current {
                    (format!("#{}", heading.id), None)
                } else {
                    (
                        format!("{}#{}", views::project_page_href(slug, number), heading.id),
                        Some(persian_digits(number as u64)),
                    )
                };

                outline.push(OutlineItem {
                    level: heading.level,
                    text: heading.text,
                    href,
                    other_page,
                });
            }

            if is_current && !html.is_empty() {
                // A heading has its own `id`; the others get one for the search.
                if !is_heading {
                    html = with_id(&html, &block_anchor(index));
                }
                blocks.push(html);
            }
        }
    }

    (blocks, outline)
}

/// The `id` of a block of a project page; `index` counts inside the page.
fn block_anchor(index: usize) -> String {
    format!("s-{index}")
}

// ---------- the texts for the search ----------

/// Every project: one entry for its title and summary, and one per block.
/// Pages and anchors are made the same way as in `render_pages`.
pub(super) async fn project_entries(db: &DatabaseConnection) -> Result<Vec<Entry>, AppError> {
    let mut entries = Vec::new();

    // The search is the same for everyone, so a draft is never in it.
    for project in queries::list_published_projects(db).await? {
        let entry = |path: String, anchor: String, text: String| Entry {
            place: project.title.clone(),
            path,
            anchor,
            text: Text::new(text),
            original: None,
            is_code: false,
            is_project: true,
            is_title: false,
        };

        entries.push(Entry {
            is_title: true,
            ..entry(
                views::project_page_href(&project.slug, 1),
                String::new(),
                format!("{}. {}", project.title, project.summary),
            )
        });

        let link_defs = link_definitions(&project.body);
        let pages = paginate(split_blocks(&project.body));
        // The same numbering of repeated headings as on the page.
        let mut used = HashSet::new();

        for (number, page_blocks) in (1..).zip(&pages) {
            for (index, block) in page_blocks.iter().enumerate() {
                let path = views::project_page_href(&project.slug, number);

                match block.kind() {
                    BlockKind::Heading => {
                        let mut html = render_project_block(block, &link_defs);

                        if let Some(heading) = register_heading(&mut html, &mut used) {
                            entries.push(Entry {
                                is_title: true,
                                ..entry(path, heading.id, heading.text)
                            });
                        }
                    }
                    BlockKind::Code => entries.push(Entry {
                        is_code: true,
                        ..entry(path, block_anchor(index), code_text(block.source()))
                    }),
                    BlockKind::Html | BlockKind::Other => {}
                    _ => entries.push(entry(
                        path,
                        block_anchor(index),
                        plain_text(block.source(), &link_defs),
                    )),
                }
            }
        }
    }

    Ok(entries)
}

// ---------- admin: the list ----------

pub async fn admin_list(State(state): State<AppState>) -> Result<Html, AppError> {
    let rows: Vec<AdminProjectRow> = queries::list_projects(&state.db)
        .await?
        .into_iter()
        .map(|p| AdminProjectRow {
            id: p.id,
            slug: p.slug,
            title: p.title,
            difficulty: p.difficulty,
            published: p.published,
            updated_at: p.updated_at.to_utc().format("%d/%m/%Y - %H:%M").to_string(),
        })
        .collect();

    Ok(views::admin_projects(&rows))
}

// ---------- admin: the form ----------

/// Reads one field of the submitted form. Missing means empty.
fn field(pairs: &[(String, String)], name: &str) -> String {
    pairs
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

/// The form has a field (`prereq`) that appears many times, which
/// `Form<struct>` cannot read. So we read the raw list of pairs.
fn read_form(pairs: &[(String, String)]) -> ProjectFormData {
    ProjectFormData {
        id: field(pairs, "id").trim().parse().ok(),
        slug: field(pairs, "slug").trim().to_lowercase(),
        title: field(pairs, "title").trim().to_string(),
        summary: field(pairs, "summary").trim().to_string(),
        difficulty: field(pairs, "difficulty").trim().to_string(),
        prerequisites: pairs
            .iter()
            .filter(|(key, _)| key == "prereq")
            .map(|(_, value)| value.clone())
            .collect(),
        crates: field(pairs, "crates")
            .replace("\r\n", "\n")
            .trim()
            .to_string(),
        body: field(pairs, "body")
            .replace("\r\n", "\n")
            .trim()
            .to_string(),
    }
}

/// Checks the form. The error is a message for the admin.
fn validate(
    data: &ProjectFormData,
    chapters: &[ChapterInfo],
) -> Result<queries::ProjectInput, &'static str> {
    if data.title.is_empty() || data.title.chars().count() > 200 {
        return Err("عنوان باید بین ۱ تا ۲۰۰ کاراکتر باشد.");
    }

    if !is_valid_slug(&data.slug) {
        return Err(
            "نشانی (slug) فقط می‌تواند حروف کوچک انگلیسی، عدد و - داشته باشد (حداکثر ۶۰ کاراکتر).",
        );
    }

    if data.summary.is_empty() || data.summary.chars().count() > 300 {
        return Err("خلاصه باید بین ۱ تا ۳۰۰ کاراکتر باشد.");
    }

    if !queries::DIFFICULTIES.contains(&data.difficulty.as_str()) {
        return Err("سطح پروژه معتبر نیست.");
    }

    if data.body.is_empty() {
        return Err("متن پروژه نمی‌تواند خالی باشد.");
    }

    if data.body.len() > MAX_BODY_BYTES {
        return Err("متن پروژه بیش از حد طولانی است.");
    }

    if book_core::is_too_complex(&data.body) {
        return Err(TOO_COMPLEX);
    }

    let crates = clean_crates(&data.crates)?;

    // Only chapters that really exist are kept, in book order.
    let prerequisites = chapters
        .iter()
        .filter(|c| data.prerequisites.contains(&c.file_name))
        .map(|c| c.file_name.as_str())
        .collect::<Vec<_>>()
        .join("\n");

    Ok(queries::ProjectInput {
        slug: data.slug.clone(),
        title: data.title.clone(),
        summary: data.summary.clone(),
        difficulty: data.difficulty.clone(),
        prerequisites,
        crates,
        body: data.body.clone(),
    })
}

/// A failed save.
/// - `json` (sent by `project-form.js`): a small JSON answer, so the page
///   stays where it is and shows the message.
/// - otherwise: the form again, with everything the admin typed, so a long
///   text is never lost.
fn form_error(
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
        views::project_form(data, &to_options(chapters), Some(message), false),
    )
        .into_response()
}

/// A good save. The admin stays on the edit page: JSON for the script,
/// a redirect back to the edit page for a normal form post.
fn saved(json: bool, id: i32) -> Response {
    if json {
        Json(SaveReply {
            ok: true,
            id: Some(id),
            error: None,
        })
        .into_response()
    } else {
        Redirect::to(&format!("/admin/projects/edit?id={id}&saved=1")).into_response()
    }
}

fn redirect_to_list() -> Response {
    Redirect::to("/admin/projects").into_response()
}

// ---------- admin: live preview ----------

/// Renders one page of the text, cut into pages exactly like the public page
/// (`paginate`), with the same page numbers under it.
pub async fn preview(Form(form): Form<PreviewForm>) -> Result<Json<PreviewReply>, AppError> {
    let slot = PREVIEW_SLOTS
        .acquire()
        .await
        .context("the preview slots are closed")?;

    // Rendering uses only the CPU, so it must not run on an async thread.
    // The slot is freed when the work ends, even if the request is cancelled.
    let reply = tokio::task::spawn_blocking(move || {
        let _slot = slot;

        render_preview(&form)
    })
    .await
    .context("the preview task failed")?;

    Ok(Json(reply))
}

fn render_preview(form: &PreviewForm) -> PreviewReply {
    // `text` is exactly what the editor shows; line numbers are counted in it.
    let text = form.body.replace("\r\n", "\n");
    let body = text.trim();

    if body.is_empty() {
        return PreviewReply::message(html! { p class="meta" { "هنوز متنی نوشته نشده است." } });
    }

    if body.len() > MAX_BODY_BYTES {
        return PreviewReply::message(
            html! { div class="alert error" { "متن پروژه بیش از حد طولانی است." } },
        );
    }

    if book_core::is_too_complex(body) {
        return PreviewReply::message(html! { div class="alert error" { (TOO_COMPLEX) } });
    }

    let link_defs = link_definitions(body);
    let blocks = split_blocks(body);
    let lines = line_ranges(&text, &blocks);
    let pages = paginate(blocks);
    let total_pages = pages.len().max(1);
    let page = form.page.unwrap_or(1).clamp(1, total_pages);

    let content: String = pages
        .get(page - 1)
        .into_iter()
        .flatten()
        .map(|block| render_preview_block(block, &link_defs, lines[block.position()]))
        .collect();

    PreviewReply {
        content,
        pager: views::preview_pager(page, total_pages).into_string(),
        label: views::page_label(page, total_pages),
        page,
    }
}

// ---------- admin: new ----------

pub async fn new_get(State(state): State<AppState>) -> Result<Html, AppError> {
    let chapters = load_chapters(&state.db).await?;

    Ok(views::project_form(
        &ProjectFormData::empty(),
        &to_options(&chapters),
        None,
        false,
    ))
}

pub async fn new_post(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    headers: HeaderMap,
    Form(pairs): Form<Vec<(String, String)>>,
) -> Result<Response, AppError> {
    let db = &state.db;
    let json = wants_json(&headers);
    let data = read_form(&pairs);
    let chapters = load_chapters(db).await?;

    let input = match validate(&data, &chapters) {
        Ok(input) => input,
        Err(message) => return Ok(form_error(json, &data, &chapters, message)),
    };

    if queries::project_by_slug(db, &input.slug).await?.is_some() {
        return Ok(form_error(json, &data, &chapters, SLUG_TAKEN));
    }

    // The project and its trail (who, when) are saved together or not at all.
    let txn = db.begin().await?;

    match queries::create_project(&txn, input).await {
        Ok(project) => {
            queries::record_direct_project(&txn, me.id, &project).await?;
            txn.commit().await?;
            state.content_changed();
            Ok(saved(json, project.id))
        }
        // Two admins saved at the same moment: the database caught it.
        Err(e) if is_unique_violation(&e) => Ok(form_error(json, &data, &chapters, SLUG_TAKEN)),
        Err(e) => Err(AppError::Internal(e)),
    }
}

// ---------- admin: edit ----------

pub async fn edit_get(
    State(state): State<AppState>,
    Query(query): Query<IdQuery>,
) -> Result<Html, AppError> {
    let db = &state.db;

    let project = queries::project_by_id(db, query.id)
        .await?
        .ok_or(AppError::NotFound)?;
    let chapters = load_chapters(db).await?;

    let data = ProjectFormData {
        id: Some(project.id),
        slug: project.slug,
        title: project.title,
        summary: project.summary,
        difficulty: project.difficulty,
        prerequisites: project.prerequisites.lines().map(str::to_string).collect(),
        crates: project.crates,
        body: project.body,
    };

    Ok(views::project_form(
        &data,
        &to_options(&chapters),
        None,
        query.saved.is_some(),
    ))
}

pub async fn edit_post(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    headers: HeaderMap,
    Form(pairs): Form<Vec<(String, String)>>,
) -> Result<Response, AppError> {
    let db = &state.db;
    let json = wants_json(&headers);
    let data = read_form(&pairs);
    let id = data.id.ok_or(AppError::NotFound)?;

    let old = queries::project_by_id(db, id)
        .await?
        .ok_or(AppError::NotFound)?;

    let chapters = load_chapters(db).await?;

    let input = match validate(&data, &chapters) {
        Ok(input) => input,
        Err(message) => return Ok(form_error(json, &data, &chapters, message)),
    };

    if let Some(other) = queries::project_by_slug(db, &input.slug).await?
        && other.id != id
    {
        return Ok(form_error(json, &data, &chapters, SLUG_TAKEN));
    }

    // The change and its trail (who, when) are saved together or not at all.
    let txn = db.begin().await?;

    match queries::update_project(&txn, id, input).await {
        Ok(Some(project)) => {
            queries::record_direct_project(&txn, me.id, &project).await?;

            // A new slug is a new file: the old file must leave the repository.
            if old.slug != project.slug {
                queries::record_removal(&txn, me.id, queries::REMOVAL_PROJECT, &old.slug).await?;
            }

            txn.commit().await?;
            state.content_changed();
            Ok(saved(json, id))
        }
        // The project was deleted while this form was open.
        Ok(None) => Err(AppError::NotFound),
        Err(e) if is_unique_violation(&e) => Ok(form_error(json, &data, &chapters, SLUG_TAKEN)),
        Err(e) => Err(AppError::Internal(e)),
    }
}

// ---------- admin: publish / back to draft ----------

pub async fn visibility(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<VisibilityForm>,
) -> Result<Response, AppError> {
    if !queries::set_project_published(&state.db, me.id, form.id, form.published).await? {
        return Err(AppError::NotFound);
    }

    // Cached pages and the search index must not keep the old state.
    state.content_changed();

    Ok(redirect_to_list())
}

// ---------- admin: delete ----------

pub async fn delete(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<DeleteForm>,
) -> Result<Response, AppError> {
    queries::delete_project_as_staff(&state.db, me.id, form.id).await?;
    state.content_changed();

    Ok(redirect_to_list())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_ranges_point_into_the_editor_text() {
        // The empty lines at the start are part of the editor text too.
        let text = "\n\n## عنوان\n\nخط یک\nخط دو\n\n```rust\nfn main() {}\n```\n";
        let blocks = split_blocks(text.trim());

        assert_eq!(line_ranges(text, &blocks), vec![(2, 2), (4, 5), (7, 9)]);
    }

    /// The sources of the blocks of every page.
    fn pages_of(text: &str) -> Vec<Vec<String>> {
        paginate(split_blocks(text))
            .iter()
            .map(|page| page.iter().map(|b| b.source().to_string()).collect())
            .collect()
    }

    #[test]
    fn a_page_starts_only_at_a_page_break() {
        let text = "یک\n\n<!-- pagebreak -->\n\n## دو\n\nسه";

        assert_eq!(pages_of(text), vec![vec!["یک"], vec!["## دو", "سه"]]);
    }

    #[test]
    fn a_long_text_without_a_break_is_one_page() {
        let text = "## عنوان\n\nمتن\n\n".repeat(100);

        assert_eq!(pages_of(&text).len(), 1);
    }

    #[test]
    fn empty_pages_are_left_out() {
        let text = "<!-- pagebreak -->\n\nیک\n\n<!--pagebreak-->\n\n<!-- pagebreak -->\n\nدو\n\n<!-- pagebreak -->";

        assert_eq!(pages_of(text), vec![vec!["یک"], vec!["دو"]]);
    }

    #[test]
    fn a_page_break_inside_code_is_only_code() {
        let text = "```html\n<!-- pagebreak -->\n```";

        assert_eq!(pages_of(text).len(), 1);
    }

    #[test]
    fn repeated_blocks_get_their_own_lines() {
        let text = "سلام\n\nسلام";
        let blocks = split_blocks(text);

        assert_eq!(line_ranges(text, &blocks), vec![(0, 0), (2, 2)]);
    }
}

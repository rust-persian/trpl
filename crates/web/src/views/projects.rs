use maud::{Html, html};
use serde_json::json;

use super::{
    contributors::{Contributor, contributor_list},
    layout::{Viewer, layout, layout_form, layout_public, layout_with_panels},
    outline::{OutlineItem, outline_panel},
    seo::{SITE_NAME, Seo},
};
use crate::routes::text::persian_digits;

const LEVELS: [&str; 3] = ["easy", "medium", "hard"];

/// At most this many chips are shown directly. The rest hide behind «+N».
const VISIBLE_CHIPS: usize = 3;

/// The card colour of a difficulty (see `.tone-*` in `admin.css`).
fn difficulty_tone(key: &str) -> &'static str {
    match key {
        "easy" => "tone-green",
        "medium" => "tone-amber",
        "hard" => "tone-red",
        _ => "tone-blue",
    }
}

/// The Persian name of a difficulty key.
fn difficulty_label(key: &str) -> &'static str {
    match key {
        "easy" => "آسان",
        "medium" => "متوسط",
        "hard" => "سخت",
        _ => "نامشخص",
    }
}

/// A link to a chapter of the book (a prerequisite).
pub struct PrereqLink {
    pub href: String,
    /// Chapter number label such as «۴.۱».
    pub label: String,
    pub title: String,
    pub translated: bool,
}

/// An external crate that the project needs.
pub struct CrateInfo {
    pub name: String,
    /// Can be empty.
    pub version: String,
    /// Why the project uses it. Can be empty.
    pub reason: String,
}

pub struct ProjectCard {
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub difficulty: String,
    pub prerequisites: Vec<PrereqLink>,
    pub crates: Vec<CrateInfo>,
    /// Not published yet: only staff get such a card.
    pub draft: bool,
}

/// Everything the project page needs. The blocks are already HTML.
pub struct ProjectPage<'a> {
    pub id: i32,
    pub slug: &'a str,
    pub title: &'a str,
    /// The full summary. The card list cuts it after two lines; here it is whole.
    pub summary: &'a str,
    pub difficulty: &'a str,
    pub prerequisites: &'a [PrereqLink],
    pub crates: &'a [CrateInfo],
    pub blocks: &'a [String],
    /// The headings of all pages, for the panel on the left.
    pub outline: &'a [OutlineItem],
    pub page: usize,
    pub total_pages: usize,
    /// See `page_label`.
    pub page_label: &'a str,
    /// Not published yet: only staff can open such a page.
    pub draft: bool,
}

pub struct AdminProjectRow {
    pub id: i32,
    pub slug: String,
    pub title: String,
    pub difficulty: String,
    pub published: bool,
    pub updated_at: String,
}

/// A chapter that can be ticked as a prerequisite in the form.
pub struct ChapterOption {
    pub file_name: String,
    pub label: String,
    pub title: String,
    pub translated: bool,
}

/// The values shown in the project form.
pub struct ProjectFormData {
    /// `None` for a new project.
    pub id: Option<i32>,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub difficulty: String,
    /// Chapter file names that are ticked.
    pub prerequisites: Vec<String>,
    /// External crates, one per line: `name|version|reason`.
    pub crates: String,
    pub body: String,
}

impl ProjectFormData {
    pub fn empty() -> Self {
        Self {
            id: None,
            slug: String::new(),
            title: String::new(),
            summary: String::new(),
            difficulty: "easy".to_string(),
            prerequisites: Vec::new(),
            crates: String::new(),
            body: String::new(),
        }
    }
}

// ---------- shared pieces ----------

fn difficulty_badge(key: &str) -> Html {
    html! {
        span class=(format!("difficulty difficulty-{key}")) {
            (difficulty_label(key))
        }
    }
}

fn draft_badge() -> Html {
    html! {
        span class="draft-badge" { "پیش‌نویس" }
    }
}

/// The button that publishes a draft, or turns a project back into a draft.
fn visibility_form(id: i32, published: bool) -> Html {
    let (value, label, class, question) = if published {
        (
            "false",
            "بازگشت به پیش‌نویس",
            "btn-outline",
            "پروژه از دید خوانندگان و از مخزن برداشته می‌شود. ادامه می‌دهید؟",
        )
    } else {
        (
            "true",
            "انتشار",
            "btn-outline btn-publish",
            "این پروژه برای همه منتشر شود؟",
        )
    };

    html! {
        form method="post" action="/admin/projects/visibility" data-confirm=(question) {
            input type="hidden" name="id" value=(id);
            input type="hidden" name="published" value=(value);
            button type="submit" class=(class) { (label) }
        }
    }
}

/// One prerequisite chip: the chapter label and its title.
fn prereq_chip(item: &PrereqLink) -> Html {
    html! {
        a class="prereq-chip" href=(item.href) {
            span class="prereq-label" { (item.label) }
            bdi lang=(if item.translated { "fa" } else { "en" })
                dir=(if item.translated { "rtl" } else { "ltr" }) {
                (item.title)
            }
        }
    }
}

/// One crate chip. It links to docs.rs. The name was checked on save
/// (letters, digits, `-`, `_`), so it is safe to put it in the address.
fn crate_chip(item: &CrateInfo) -> Html {
    html! {
        a class="prereq-chip crate-chip"
          href=(format!("https://docs.rs/{}", item.name))
          target="_blank"
          rel="noopener noreferrer"
          dir="ltr"
          title=(item.reason) {
            span class="crate-name" { (item.name) }
            @if !item.version.is_empty() {
                span class="crate-version" { (item.version) }
            }
        }
    }
}

/// The «+N» button. `project-more.js` finds the `<dialog>` that sits next
/// to it and opens it. `hidden` is how many chips are not shown.
pub(super) fn more_button(hidden: usize, total: usize) -> Html {
    html! {
        button type="button"
               class="more-chip"
               data-more-open=""
               aria-haspopup="dialog"
               title="نمایش همه"
               aria-label=(format!("نمایش همه‌ی {total} مورد")) {
            // `+` and the number stay in this order even in a right-to-left page.
            bdi dir="ltr" { "+" (hidden) }
        }
    }
}

/// The box in the middle of the screen. `<dialog>` gives us the dark
/// backdrop, the Escape key and the focus handling for free.
pub(super) fn more_dialog(title: &str, body: Html) -> Html {
    html! {
        dialog class="more-dialog" aria-label=(title) {
            div class="more-dialog-inner" {
                div class="more-dialog-head" {
                    h2 class="more-dialog-title" { (title) }
                    // `method="dialog"` closes the box without sending anything.
                    form method="dialog" {
                        button type="submit" class="more-dialog-close" { "بستن" }
                    }
                }
                (body)
            }
        }
    }
}

/// «پیش‌نیازها: [۴.۱ مالکیت] [۵ ساختارها] [۶ enum ها] [+۲]».
/// Only the first `VISIBLE_CHIPS` are shown; the dialog has all of them.
fn prerequisite_list(items: &[PrereqLink]) -> Html {
    let (shown, rest) = items.split_at(items.len().min(VISIBLE_CHIPS));

    html! {
        div class="project-prereqs" {
            span class="project-prereqs-title" { "پیش‌نیازها:" }
            @if items.is_empty() {
                span class="meta" { "پیش‌نیاز خاصی ندارد" }
            } @else {
                ul class="prereq-list" {
                    @for item in shown {
                        li { (prereq_chip(item)) }
                    }
                    @if !rest.is_empty() {
                        li { (more_button(rest.len(), items.len())) }
                    }
                }
                @if !rest.is_empty() {
                    (more_dialog(
                        "همه‌ی پیش‌نیازها",
                        html! {
                            ul class="more-list" {
                                @for item in items {
                                    li { (prereq_chip(item)) }
                                }
                            }
                        },
                    ))
                }
            }
        }
    }
}

/// «Crate های بیرونی: [argon2 0.5] [rand 0.8] [+۴]». Every chip links to docs.rs.
/// The dialog also shows why every crate is used.
fn crate_list(items: &[CrateInfo]) -> Html {
    let (shown, rest) = items.split_at(items.len().min(VISIBLE_CHIPS));

    html! {
        div class="project-prereqs project-crates" {
            span class="project-prereqs-title" { "Crate های بیرونی:" }
            @if items.is_empty() {
                span class="meta" { "فقط کتابخانه‌ی استاندارد" }
            } @else {
                ul class="prereq-list" {
                    @for item in shown {
                        li { (crate_chip(item)) }
                    }
                    @if !rest.is_empty() {
                        li { (more_button(rest.len(), items.len())) }
                    }
                }
                @if !rest.is_empty() {
                    (more_dialog(
                        "همه‌ی Crate های بیرونی",
                        html! {
                            ul class="more-list" {
                                @for item in items {
                                    li class=[(!item.reason.is_empty()).then_some("with-reason")] {
                                        (crate_chip(item))
                                        @if !item.reason.is_empty() {
                                            span class="more-reason" { (item.reason) }
                                        }
                                    }
                                }
                            }
                        },
                    ))
                }
            }
        }
    }
}

/// On the project page: a short line about why every crate is used.
fn crate_reasons(items: &[CrateInfo]) -> Html {
    let with_reason: Vec<&CrateInfo> = items.iter().filter(|c| !c.reason.is_empty()).collect();

    html! {
        @if !with_reason.is_empty() {
            ul class="crate-reasons" {
                @for item in with_reason {
                    li {
                        code { (item.name) }
                        " — "
                        (item.reason)
                    }
                }
            }
        }
    }
}

pub fn project_page_href(slug: &str, page: usize) -> String {
    if page <= 1 {
        format!("/projects/{slug}")
    } else {
        format!("/projects/{slug}?page={page}")
    }
}

// ---------- public: the card list ----------

pub fn projects_index(cards: &[ProjectCard], contributors: &[Contributor], viewer: Viewer) -> Html {
    let seo = Seo {
        title: "پروژه‌های تمرینی Rust".to_string(),
        description: "پروژه‌های عملی و قدم‌به‌قدم Rust از سطح آسان تا سخت، برای تمرین مطالب کتاب رسمی Rust به فارسی.".to_string(),
        path: "/projects".to_string(),
        og_type: "website",
        index: true,
        breadcrumbs: vec![
            (SITE_NAME.to_string(), "/".to_string()),
            ("پروژه‌ها".to_string(), "/projects".to_string()),
        ],
        data: None,
    };

    layout_public(
        &seo,
        viewer,
        html! {
            h1 { "پروژه‌های Rust" }
            p class="meta" {
                "با ساختن پروژه‌ی واقعی، مطالبی که از کتاب یاد گرفته‌اید را تمرین کنید."
            }
            dl class="book-info" {
                dt { "مشارکت کنندگان" }
                dd { (contributor_list(contributors)) }
            }

            @if cards.is_empty() {
                p { "هنوز پروژه‌ای ثبت نشده است." }
            }

            div class="project-grid" {
                @for card in cards {
                    article class={ "project-card " (difficulty_tone(&card.difficulty)) } {
                        div class="project-card-top" {
                            (difficulty_badge(&card.difficulty))
                            @if card.draft {
                                " "
                                (draft_badge())
                            }
                        }
                        h2 class="project-card-title" {
                            a href=(format!("/projects/{}", card.slug)) { (card.title) }
                        }
                        p class="project-card-summary" { (card.summary) }
                        (prerequisite_list(&card.prerequisites))
                        (crate_list(&card.crates))
                        // The whole card is already a link (the title), so this is only a hint.
                        span class="project-card-more" aria-hidden="true" { "مشاهده‌ی پروژه ←" }
                    }
                }
            }

            @if viewer.is_staff() {
                p { a href="/admin/projects" { "مدیریت پروژه‌ها" } }
            }
        },
    )
}

// ---------- public: one project ----------

pub fn project_page(p: &ProjectPage<'_>, viewer: Viewer) -> Html {
    // Staff edit the project; a contributor sends a suggestion.
    let (edit_href, edit_label) = if viewer.is_staff() {
        (format!("/admin/projects/edit?id={}", p.id), "ویرایش پروژه")
    } else {
        (format!("/suggest/project?id={}", p.id), "پیشنهاد ویرایش")
    };

    layout_with_panels(
        &project_seo(p),
        viewer,
        None,
        outline_panel(p.outline),
        html! {
            div class="project-top" {
                a class="project-back" href="/projects" { "→ همه‌ی پروژه‌ها" }
                (difficulty_badge(p.difficulty))
                @if !p.page_label.is_empty() {
                    span class="meta" { (p.page_label) }
                }
                @if viewer.is_member() {
                    a class="btn-outline project-edit" href=(edit_href) { (edit_label) }
                }
            }

            @if p.draft {
                div class="alert warning draft-banner" {
                    span { "این پروژه پیش‌نویس است و فقط مدیران آن را می‌بینند." }
                    (visibility_form(p.id, false))
                }
            }

            h1 { (p.title) }
            // The card list cuts the summary after two lines; here it is shown whole.
            p class="meta" style="margin-bottom: 1rem" { (p.summary) }
            (prerequisite_list(p.prerequisites))
            (crate_list(p.crates))
            (crate_reasons(p.crates))

            article class="prose-content" {
                @for block in p.blocks {
                    (Html::from_already_escaped(block.clone()))
                }
            }

            (pager(PagerTarget::Reader(p.slug), p.page, p.total_pages))
        },
    )
}

/// Every page of a project has its own title and address for search engines.
fn project_seo(p: &ProjectPage<'_>) -> Seo {
    let title = if p.page > 1 {
        format!("{} - صفحه‌ی {}", p.title, persian_digits(p.page as u64))
    } else {
        p.title.to_string()
    };

    Seo {
        title,
        description: p.summary.to_string(),
        path: project_page_href(p.slug, p.page),
        og_type: "article",
        index: !p.draft,
        breadcrumbs: vec![
            (SITE_NAME.to_string(), "/".to_string()),
            ("پروژه‌ها".to_string(), "/projects".to_string()),
            (p.title.to_string(), project_page_href(p.slug, 1)),
        ],
        data: Some(json!({
            "@context": "https://schema.org",
            "@type": "LearningResource",
            "name": p.title,
            "description": p.summary,
            "inLanguage": "fa",
            "learningResourceType": "project",
            "isAccessibleForFree": true,
        })),
    }
}

// ---------- the page numbers of a project ----------

/// Up to this many pages, every number is shown.
const SHOW_ALL_PAGES: usize = 9;

/// With more pages: how many numbers are shown on each side of the current one.
const PAGES_AROUND: usize = 2;

/// The numbers of the pager, `None` means «…». The first page, the last page
/// and the neighbours of the current page are always there.
fn page_window(current: usize, total: usize) -> Vec<Option<usize>> {
    if total <= SHOW_ALL_PAGES {
        return (1..=total).map(Some).collect();
    }

    let from = current.saturating_sub(PAGES_AROUND).max(1);
    let to = (current + PAGES_AROUND).min(total);
    let mut items = Vec::new();
    let mut last = 0;

    for page in 1..=total {
        if page != 1 && page != total && !(from..=to).contains(&page) {
            continue;
        }

        // «…» that hides only one page is useless: show that number instead.
        if page - last == 2 {
            items.push(Some(page - 1));
        } else if page - last > 2 {
            items.push(None);
        }

        items.push(Some(page));
        last = page;
    }

    items
}

/// «صفحه‌ی ۲ از ۳». Empty when there is only one page.
pub fn page_label(page: usize, total_pages: usize) -> String {
    if total_pages > 1 {
        format!(
            "صفحه‌ی {} از {}",
            persian_digits(page as u64),
            persian_digits(total_pages as u64),
        )
    } else {
        String::new()
    }
}

/// Where the pager is used. It looks the same in both places.
#[derive(Clone, Copy)]
enum PagerTarget<'a> {
    /// The public page of a project: normal links, so it works without
    /// JavaScript and search engines can follow it.
    Reader(&'a str),
    /// The preview of the editor: buttons that `project-form.js` handles,
    /// because a link would leave the form.
    Preview,
}

/// One number of the pager that is not the current page.
fn pager_number(target: PagerTarget<'_>, n: usize) -> Html {
    let label = format!("صفحه‌ی {n}");

    html! {
        @match target {
            PagerTarget::Reader(slug) => {
                a class="jump-page" href=(project_page_href(slug, n)) aria-label=(label) {
                    (persian_digits(n as u64))
                }
            }
            PagerTarget::Preview => {
                button type="button" class="jump-page" data-preview-page=(n) aria-label=(label) {
                    (persian_digits(n as u64))
                }
            }
        }
    }
}

/// «قبلی» or «بعدی». `page` is `None` on the first or the last page.
fn pager_step(target: PagerTarget<'_>, page: Option<usize>, rel: &str, text: &str) -> Html {
    html! {
        @match (page, target) {
            (Some(n), PagerTarget::Reader(slug)) => {
                a class="jump-step" rel=(rel) href=(project_page_href(slug, n)) { (text) }
            }
            (Some(n), PagerTarget::Preview) => {
                button type="button" class="jump-step" data-preview-page=(n) { (text) }
            }
            (None, _) => {
                span class="jump-step is-disabled" aria-hidden="true" { (text) }
            }
        }
    }
}

/// «برو به صفحه». The preview cannot use a `<form>` here, because a form
/// inside the project form is not allowed.
fn pager_jump(target: PagerTarget<'_>, total: usize) -> Html {
    html! {
        @match target {
            PagerTarget::Reader(slug) => {
                form class="jump-form" method="get" action=(project_page_href(slug, 1)) {
                    label for="jump-input" { "برو به صفحه" }
                    input id="jump-input" type="number" name="page" required
                          min="1" max=(total) inputmode="numeric";
                    button type="submit" { "برو" }
                }
            }
            PagerTarget::Preview => {
                div class="jump-form" {
                    label for="preview-jump-input" { "برو به صفحه" }
                    input id="preview-jump-input" type="number" min="1" max=(total)
                          inputmode="numeric";
                    button type="button" data-preview-jump="" { "برو" }
                }
            }
        }
    }
}

/// «قبلی ۱ ۲ ۳ … ۱۲ بعدی». Only for projects with more than one page.
fn pager(target: PagerTarget<'_>, page: usize, total: usize) -> Html {
    html! {
        @if total > 1 {
            nav class="page-jump" aria-label="صفحه‌بندی پروژه" {
                div class="jump-row" {
                    (pager_step(target, (page > 1).then(|| page - 1), "prev", "→ قبلی"))

                    ol class="jump-list" {
                        @for item in page_window(page, total) {
                            li {
                                @match item {
                                    Some(n) if n == page => {
                                        span class="jump-page is-current" aria-current="page" {
                                            (persian_digits(n as u64))
                                        }
                                    }
                                    Some(n) => { (pager_number(target, n)) }
                                    None => {
                                        span class="jump-gap" { "…" }
                                    }
                                }
                            }
                        }
                    }

                    (pager_step(target, (page < total).then(|| page + 1), "next", "بعدی ←"))
                }

                // Many pages hide some numbers, so the reader can type one.
                @if total > SHOW_ALL_PAGES {
                    (pager_jump(target, total))
                }
            }
        }
    }
}

/// The pager under the preview of the editor.
pub fn preview_pager(page: usize, total_pages: usize) -> Html {
    pager(PagerTarget::Preview, page, total_pages)
}

// ---------- admin: the list ----------

pub fn admin_projects(rows: &[AdminProjectRow]) -> Html {
    layout(
        "مدیریت پروژه‌ها",
        true,
        html! {
            h1 { "مدیریت پروژه‌ها" }

            div class="admin-actions" {
                a class="btn-outline" href="/admin/projects/new" { "پروژه‌ی جدید" }
            }

            @if rows.is_empty() {
                p { "هنوز پروژه‌ای ثبت نشده است." }
            } @else {
                ul class="admin-project-list" {
                    @for row in rows {
                        li class={ "admin-project " (difficulty_tone(&row.difficulty)) } {
                            div class="admin-project-info" {
                                a class="admin-project-title"
                                  href=(format!("/projects/{}", row.slug)) { (row.title) }
                                div class="admin-project-meta" {
                                    (difficulty_badge(&row.difficulty))
                                    @if !row.published {
                                        (draft_badge())
                                    }
                                    span { "آخرین ویرایش: " bdi dir="ltr" { (row.updated_at) } }
                                }
                            }
                            div class="admin-project-actions" {
                                a class="btn-outline"
                                  href=(format!("/admin/projects/edit?id={}", row.id)) {
                                    "ویرایش"
                                }
                                (visibility_form(row.id, row.published))
                                form method="post"
                                     action="/admin/projects/delete"
                                     data-confirm="آیا از حذف این پروژه مطمئن هستید؟" {
                                    input type="hidden" name="id" value=(row.id);
                                    button type="submit" class="btn-danger" { "حذف" }
                                }
                            }
                        }
                    }
                }
            }

            p { a href="/admin" { "→ بازگشت به پنل" } }
        },
    )
}

// ---------- admin: the form ----------

/// The short rule shown on the card of a difficulty.
fn difficulty_hint(key: &str) -> &'static str {
    match key {
        "easy" => "یک مفهوم اصلی؛ امضاها و ساختار داده شده؛ فقط کتابخانه‌ی استاندارد.",
        "medium" => "ترکیب چند مفهوم؛ بخشی از طراحی با خواننده؛ مدیریت خطا و تست.",
        "hard" => {
            "طراحی با خواننده؛ lifetime، هم‌زمانی یا async؛ خطاهایی که پیدا کردنشان زمان می‌برد."
        }
        _ => "",
    }
}

/// The group of a chapter in the prerequisite picker, taken from its file name
/// (`ch04-01-...` belongs to chapter 4).
fn chapter_group(file_name: &str) -> String {
    if file_name.starts_with("appendix") {
        return "پیوست‌ها".to_string();
    }

    let number: Option<u64> = file_name.strip_prefix("ch").and_then(|rest| {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        digits.parse().ok()
    });

    match number {
        Some(n) if n > 0 => format!("فصل {}", persian_digits(n)),
        _ => "آغاز کتاب".to_string(),
    }
}

/// Splits the chapters (already in book order) into their groups.
fn group_chapters(chapters: &[ChapterOption]) -> Vec<(String, Vec<&ChapterOption>)> {
    let mut groups: Vec<(String, Vec<&ChapterOption>)> = Vec::new();

    for chapter in chapters {
        let group = chapter_group(&chapter.file_name);

        match groups.last_mut() {
            Some((name, items)) if *name == group => items.push(chapter),
            _ => groups.push((group, vec![chapter])),
        }
    }

    groups
}

fn chapter_title(chapter: &ChapterOption) -> Html {
    html! {
        bdi lang=(if chapter.translated { "fa" } else { "en" })
            dir=(if chapter.translated { "rtl" } else { "ltr" }) {
            (chapter.title)
        }
    }
}

/// The numbered heading of one card of the form.
fn form_card_head(number: u64, title: &str, hint: &str) -> Html {
    html! {
        div class="form-card-head" {
            span class="form-card-number" aria-hidden="true" { (persian_digits(number)) }
            div {
                h2 class="form-card-title" { (title) }
                p class="form-card-hint" { (hint) }
            }
        }
    }
}

/// Title, address, summary and difficulty.
fn details_card(data: &ProjectFormData, suggest: bool) -> Html {
    html! {
        section class="form-card" {
            (form_card_head(1, "مشخصات پروژه", "همان چیزی که خواننده روی کارت پروژه می‌بیند."))

            div class="form-row" {
                label class="field" {
                    span class="field-label" { "عنوان" }
                    input type="text" name="title" required maxlength="200" value=(data.title);
                }

                label class="field" {
                    span class="field-label" { "نشانی (slug)" }
                    input type="text"
                          name="slug"
                          required
                          maxlength="60"
                          pattern="[a-z0-9\\-]+"
                          dir="ltr"
                          autocomplete="off"
                          readonly[suggest]
                          value=(data.slug);
                    span class="field-note" {
                        @if suggest {
                            "ثابت است و تغییر نمی‌کند."
                        } @else {
                            "فقط حروف کوچک انگلیسی، عدد و -"
                        }
                    }
                }
            }

            label class="field" {
                span class="field-label" { "خلاصه" }
                input type="text" name="summary" required maxlength="300" value=(data.summary);
                span class="field-note" { "حداکثر ۳۰۰ کاراکتر؛ روی کارت دو خط اول دیده می‌شود." }
            }

            fieldset class="field" {
                legend class="field-label" { "سطح سختی" }
                div class="level-options" {
                    @for key in LEVELS {
                        @let is_checked = data.difficulty == key;
                        label class={ "level-card " (difficulty_tone(key)) } {
                            input type="radio" name="difficulty" value=(key) required checked[is_checked];
                            span class="level-body" {
                                span class="level-name" { (difficulty_label(key)) }
                                span class="level-hint" { (difficulty_hint(key)) }
                            }
                        }
                    }
                }
                details class="form-guide" {
                    summary { "چطور سطح را انتخاب کنم؟" }
                    p { "برای خواننده‌ای که پیش‌نیازها را خوانده، به هر مورد ۰، ۱ یا ۲ امتیاز بدهید:" }
                    ul {
                        li { "مفاهیم: یک مفهوم اصلی (۰)، دو یا سه (۱)، بیشتر (۲)." }
                        li { "مالکیت و نوع‌ها: قرض‌گیری ساده (۰)، generic و trait (۱)، lifetime یا smart pointer (۲)." }
                        li { "طراحی: امضاها داده شده (۰)، بخشی با خواننده (۱)، همه با خواننده (۲)." }
                        li { "دنیای بیرون: محاسبه در حافظه (۰)، فایل یا ورودی کاربر (۱)، شبکه، پایگاه داده، thread یا async (۲)." }
                        li { "تست و اشکال‌زدایی: تست‌ها داده شده (۰)، بخشی را خواننده می‌نویسد (۱)، طراحی تست سخت است (۲)." }
                    }
                    p { "جمع ۰ تا ۳: آسان ، ۴ تا ۶: متوسط ، ۷ تا ۱۰: سخت." }
                }
            }
        }
    }
}

/// The picker of the prerequisites: a search box, the chosen chapters and one
/// foldable group per chapter. `project-fields.js` adds the search and chips;
/// without it the groups and checkboxes still work.
fn prerequisites_card(data: &ProjectFormData, chapters: &[ChapterOption]) -> Html {
    html! {
        section class="form-card" {
            (form_card_head(
                2,
                "پیش‌نیازها از کتاب TRPL",
                "فقط بخش‌هایی که بدون آن‌ها خواننده در نوشتن کد گیر می‌کند.",
            ))

            @if chapters.is_empty() {
                p class="meta" { "هنوز فصلی وارد نشده است (just import)." }
            } @else {
                details class="form-guide" {
                    summary { "چطور پیش‌نیاز را انتخاب کنم؟" }
                    ul {
                        li { "از کد نهایی پروژه شروع کنید و مفهوم‌هایش را فهرست کنید." }
                        li { "برای هر مفهوم دقیق‌ترین زیربخش را بزنید، نه کل فصل." }
                        li { "آنچه بخش انتخاب‌شده‌ی دیگری حتماً بر آن تکیه دارد، دوباره نزنید." }
                        li { "چیزی که خود پروژه کامل توضیح می‌دهد پیش‌نیاز نیست." }
                    }
                }

                input type="search"
                      class="prereq-search"
                      id="prereq-search"
                      placeholder="جستجو در عنوان یا شماره‌ی بخش…"
                      aria-label="جستجو در بخش‌های کتاب"
                      autocomplete="off"
                      hidden;

                div class="prereq-selected" id="prereq-selected" aria-live="polite" hidden {}

                div class="prereq-groups" {
                    @for (group, items) in group_chapters(chapters) {
                        @let chosen = items
                            .iter()
                            .filter(|c| data.prerequisites.contains(&c.file_name))
                            .count();

                        details class="prereq-group" open[chosen > 0] {
                            summary {
                                span class="prereq-group-name" { (group) }
                                @if let Some(first) = items.first() {
                                    span class="prereq-group-title" { (chapter_title(first)) }
                                }
                                span class="prereq-group-count" hidden[chosen == 0] {
                                    (persian_digits(chosen as u64))
                                }
                            }
                            div class="prereq-options" {
                                @for chapter in &items {
                                    @let is_checked = data.prerequisites.contains(&chapter.file_name);
                                    label class="check" {
                                        input type="checkbox"
                                              name="prereq"
                                              value=(chapter.file_name)
                                              checked[is_checked];
                                        span class="prereq-label" { (chapter.label) }
                                        (chapter_title(chapter))
                                    }
                                }
                            }
                        }
                    }
                }

                p class="meta" id="prereq-empty" hidden { "بخشی با این عبارت پیدا نشد." }
            }
        }
    }
}

/// The external crates. The textarea is what gets sent; `project-fields.js`
/// shows it as one row of boxes per crate.
fn crates_card(data: &ProjectFormData) -> Html {
    html! {
        section class="form-card" {
            (form_card_head(
                3,
                "Crate های بیرونی",
                "اگر پروژه فقط با کتابخانه‌ی استاندارد ساخته می‌شود، خالی بگذارید.",
            ))

            div id="crate-editor" {
                label class="field" {
                    span class="field-label" { "هر خط یک crate، به شکل نام|نسخه|دلیل" }
                    textarea class="crates-box"
                             name="crates"
                             dir="ltr"
                             rows="4"
                             autocomplete="off"
                             spellcheck="false"
                             placeholder="argon2|0.5|هش کردن رمز عبور" { (data.crates) }
                }
            }
        }
    }
}

// ---------- admin: the form (the page) ----------

/// Who the form is for: an admin saves the project directly, a contributor
/// sends a suggestion that waits for a review.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ProjectFormMode {
    Direct,
    Suggest,
}

/// The add / edit form of a project (for staff).
///
/// `saved` is true right after a save that came from a normal form post
/// (`?saved=1`); the save bar then shows «ذخیره شد».
/// `project-form.js` saves without leaving the page and updates that text itself.
pub fn project_form(
    data: &ProjectFormData,
    chapters: &[ChapterOption],
    error: Option<&str>,
    saved: bool,
) -> Html {
    project_form_view(ProjectFormMode::Direct, data, chapters, error, saved)
}

/// The same form for a contributor: it sends a suggestion.
pub fn suggest_project_form(
    data: &ProjectFormData,
    chapters: &[ChapterOption],
    error: Option<&str>,
    saved: bool,
) -> Html {
    project_form_view(ProjectFormMode::Suggest, data, chapters, error, saved)
}

fn project_form_view(
    mode: ProjectFormMode,
    data: &ProjectFormData,
    chapters: &[ChapterOption],
    error: Option<&str>,
    saved: bool,
) -> Html {
    let suggest = mode == ProjectFormMode::Suggest;

    let (page_title, action) = match mode {
        ProjectFormMode::Suggest => ("پیشنهاد ویرایش پروژه", "/suggest/project"),
        ProjectFormMode::Direct if data.id.is_some() => ("ویرایش پروژه", "/admin/projects/edit"),
        ProjectFormMode::Direct => ("پروژه‌ی جدید", "/admin/projects/new"),
    };

    let viewer = if suggest {
        Viewer::Contributor
    } else {
        Viewer::Staff
    };

    let save_label = if suggest {
        "ارسال پیشنهاد"
    } else {
        "ذخیره"
    };
    let back_href = if suggest {
        format!("/projects/{}", data.slug)
    } else {
        "/admin/projects".to_string()
    };
    let back_label = if suggest {
        "→ بازگشت به پروژه"
    } else {
        "→ بازگشت به فهرست پروژه‌ها"
    };

    layout_form(
        page_title,
        viewer,
        "wide-page",
        html! {
            // Always in the page (hidden when empty), so the script can show errors in it.
            div class="alert error" id="form-alert" role="alert" hidden[error.is_none()] {
                @if let Some(err) = error {
                    (err)
                }
            }

            @if !suggest {
                p class="meta" {
                    "پروژه‌ی جدید به‌صورت پیش‌نویس ذخیره می‌شود. انتشار و بازگشت به پیش‌نویس "
                    "از «مدیریت پروژه‌ها» انجام می‌شود. ذخیره‌ی پروژه‌ی منتشرشده بلافاصله دیده می‌شود."
                }
            }

            @if suggest {
                div class="alert" {
                    "پیشنهاد شما ابتدا توسط مدیران بازبینی می‌شود و تا آن زمان پروژه تغییری نمی‌کند. "
                    "هر بار که ارسال کنید، پیشنهاد در انتظار قبلی شما برای این پروژه جایگزین می‌شود. "
                    "با ارسال، اجازه می‌دهید متن شما با مجوز پروژه منتشر شود "
                    "و نام کاربری GitHub شما به‌عنوان مشارکت‌کننده‌ی این پروژه ثبت شود."
                }
            }

            form method="post" action=(action) class="translate-form project-form" {
                @if let Some(id) = data.id {
                    input type="hidden" name="id" value=(id);
                }

                div class="project-fields" {
                    (details_card(data, suggest))
                    (prerequisites_card(data, chapters))
                    (crates_card(data))
                }

                // The editor, its preview and the save bar live in one box.
                // `project-form.js` makes this whole box fullscreen, so the
                // save button is always inside it.
                div class="editor-shell" id="editor-shell" {
                    div class="editor-toolbar" {
                        label class="panel-title" for="project-body" { "متن پروژه (Markdown)" }
                        div class="editor-tools" {
                            button type="button"
                                   class="editor-btn"
                                   id="editor-break-btn"
                                   title="از خطی که مکان‌نما روی آن است، صفحه‌ی بعد شروع می‌شود" {
                                "صفحه‌ی بعد"
                            }
                            button type="button"
                                   class="editor-btn"
                                   id="editor-preview-btn"
                                   aria-pressed="false" {
                                "پیش‌نمایش"
                            }
                            button type="button"
                                   class="editor-btn"
                                   id="editor-fullscreen-btn"
                                   aria-pressed="false" {
                                "تمام‌صفحه"
                            }
                        }
                    }

                    p class="meta project-help" {
                        "عنوان اصلی (#) را ننویسید؛ عنوان پروژه خودکار بالای صفحه می‌آید. "
                        "بلوک‌های کد برای خواننده بسته می‌مانند. "
                        "صفحه‌بندی دستی است: مکان‌نما را روی خطی بگذارید که باید اول صفحه‌ی بعد باشد "
                        "و دکمه‌ی «صفحه‌ی بعد» را بزنید (خط "
                        code dir="ltr" { "<!-- pagebreak -->" }
                        " اضافه می‌شود؛ برای حذف صفحه‌بندی همان خط را پاک کنید). "
                        "پیش‌نمایش همین صفحه‌ها را نشان می‌دهد."
                    }

                    div class="editor-panes" {
                        div class="editor-pane editor-pane-write" {
                            textarea class="translate-box project-body"
                                     id="project-body"
                                     name="body"
                                     dir="auto"
                                     autocomplete="off"
                                     placeholder="متن پروژه را اینجا با Markdown بنویسید..." { (data.body) }
                        }

                        div class="editor-pane editor-pane-preview" id="editor-preview" hidden {
                            p class="preview-status meta" id="preview-status" {}
                            article class="prose-content preview-content" id="preview-content" {}
                            div id="preview-pager" {}
                        }
                    }

                    div class="translate-bar" {
                        button type="submit" id="save-btn" { (save_label) }

                        span class="translate-hint" {
                            kbd class="translate-kbd" { "Ctrl + Enter" }
                            " برای ذخیره"
                        }

                        span class="save-status"
                             id="save-status"
                             role="status"
                             aria-live="polite"
                             data-state=[saved.then_some("saved")] {
                            @if saved {
                                "ذخیره شد ✓"
                            }
                        }

                        a class="translate-back" href=(back_href) {
                            (back_label)
                        }
                    }
                }
            }
        },
    )
}

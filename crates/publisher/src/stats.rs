//! The two report files that the publisher keeps up to date:
//! `CONTRIBUTORS.md` (who did what) and `STATUS.md` (how far the book is).
//!
//! Both count only what is already in the repository: a suggestion counts
//! once its commit exists, and a translation counts once it is reviewed.
//! There is no date inside the files, so they change only when a number of
//! changes, and then the publisher makes one commit for them.

use crate::{content::Files, queue};
use anyhow::Result;
use entity::{
    blocks, chapters, project_suggestions, projects, translation_suggestions, users, versions,
};
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect,
};
use std::collections::HashMap;

const APPROVED: &str = "approved";
const TRANSLATABLE: [&str; 5] = ["heading", "paragraph", "quote", "list", "table"];
const BAR_WIDTH: u64 = 20;

/// (author, reviewer) of one published suggestion.
type Pair = (Option<i32>, Option<i32>);

#[derive(Default)]
struct Tally {
    translations: u32,
    projects: u32,
    reviews: u32,
}

impl Tally {
    fn total(&self) -> u32 {
        self.translations + self.projects + self.reviews
    }
}

#[derive(Default)]
struct ChapterStat {
    title: Option<String>,
    total: u64,
    done: u64,
}

pub async fn render(db: &DatabaseConnection) -> Result<Files> {
    let users = queue::users_by_id(db).await?;

    let mut tally: HashMap<i32, Tally> = HashMap::new();
    count(&mut tally, &translation_pairs(db).await?, false);
    count(&mut tally, &project_pairs(db).await?, true);

    let mut files: Files = vec![(
        "CONTRIBUTORS.md".to_string(),
        render_contributors(&users, &tally),
    )];

    if let Some(status) = render_status(db).await? {
        files.push(("STATUS.md".to_string(), status));
    }

    Ok(files)
}

// ---------- contributors ----------

async fn translation_pairs(db: &DatabaseConnection) -> Result<Vec<Pair>> {
    let rows = translation_suggestions::Entity::find()
        .select_only()
        .column(translation_suggestions::Column::AuthorId)
        .column(translation_suggestions::Column::ReviewerId)
        .filter(translation_suggestions::Column::Status.eq(APPROVED))
        .filter(translation_suggestions::Column::CommitSha.is_not_null())
        .into_tuple::<Pair>()
        .all(db)
        .await?;

    Ok(rows)
}

async fn project_pairs(db: &DatabaseConnection) -> Result<Vec<Pair>> {
    let rows = project_suggestions::Entity::find()
        .select_only()
        .column(project_suggestions::Column::AuthorId)
        .column(project_suggestions::Column::ReviewerId)
        .filter(project_suggestions::Column::Status.eq(APPROVED))
        .filter(project_suggestions::Column::CommitSha.is_not_null())
        .into_tuple::<Pair>()
        .all(db)
        .await?;

    Ok(rows)
}

fn count(tally: &mut HashMap<i32, Tally>, pairs: &[Pair], projects: bool) {
    for (author, reviewer) in pairs {
        if let Some(author) = author {
            let entry = tally.entry(*author).or_default();

            if projects {
                entry.projects += 1;
            } else {
                entry.translations += 1;
            }
        }

        // A review counts only when somebody else wrote the text.
        if let Some(reviewer) = reviewer
            && Some(*reviewer) != *author
        {
            tally.entry(*reviewer).or_default().reviews += 1;
        }
    }
}

/// GitHub logins are letters, digits and hyphens. Anything else is not
/// written into a link.
fn is_login(login: &str) -> bool {
    !login.is_empty()
        && login.len() <= 39
        && login.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn role_label(role: &str) -> &'static str {
    match role {
        "owner" => "مالک",
        "admin" => "مدیر",
        "contributor" => "مشارکت‌کننده",
        _ => "—",
    }
}

fn render_contributors(users: &HashMap<i32, users::Model>, tally: &HashMap<i32, Tally>) -> String {
    let mut rows: Vec<(&str, &str, &Tally)> = Vec::new();

    for (id, entry) in tally {
        let Some(user) = users.get(id) else {
            continue;
        };
        let Some(login) = user.github_login.as_deref() else {
            continue;
        };

        if is_login(login) {
            rows.push((login, user.role.as_str(), entry));
        }
    }

    rows.sort_by(|a, b| {
        b.2.total()
            .cmp(&a.2.total())
            .then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
    });

    let mut out = String::from(
        "<div dir=\"rtl\">\n\n# مشارکت‌کنندگان\n\n\
         این فایل را ربات انتشار از روی پایگاه داده می‌سازد؛ دستی ویرایشش نکنید.\n\n\
         هر عدد، تعداد تغییرهای تأییدشده‌ای است که **در همین مخزن کامیت شده‌اند**:\n\n\
         - **ترجمه** و **پروژه**: تغییرهایی که خود شخص نوشته یا مستقیم ذخیره کرده است.\n\
         - **بازبینی**: پیشنهادهای دیگران که این شخص بررسی و تأیید کرده است.\n\n\
         سهم هر نفر در تاریخچهٔ Git هم با نام خودش ثبت شده است.\n\n",
    );

    if rows.is_empty() {
        out.push_str("هنوز مشارکتی ثبت نشده است.\n\n</div>\n");
        return out;
    }

    out.push_str("| | مشارکت‌کننده | نقش | ترجمه | پروژه | بازبینی |\n");
    out.push_str("|---|---|---|---:|---:|---:|\n");

    for (login, role, entry) in rows {
        out.push_str(&format!(
            "| <img src=\"https://github.com/{login}.png?size=40\" width=\"20\" height=\"20\" alt=\"\"> \
             | [{login}](https://github.com/{login}) | {} | {} | {} | {} |\n",
            role_label(role),
            entry.translations,
            entry.projects,
            entry.reviews,
        ));
    }

    out.push_str("\n</div>\n");

    out
}

// ---------- status of the book ----------

/// `# Title {#id}` -> `Title`, and nothing that can break a table cell.
fn clean_title(source: &str) -> String {
    let text = source.trim().trim_start_matches('#').trim();
    let text = text.split(" {#").next().unwrap_or(text);

    text.replace(['|', '\n', '\r'], " ").trim().to_string()
}

fn percent(done: u64, total: u64) -> u64 {
    (done * 100).checked_div(total).unwrap_or(0)
}

fn bar(percent: u64) -> String {
    let filled = (percent * BAR_WIDTH / 100).min(BAR_WIDTH);

    format!(
        "{}{}",
        "█".repeat(filled as usize),
        "░".repeat((BAR_WIDTH - filled) as usize)
    )
}

async fn render_status(db: &DatabaseConnection) -> Result<Option<String>> {
    let Some(version) = versions::Entity::find().order_by_id_desc().one(db).await? else {
        return Ok(None);
    };

    let reviewed = queue::reviewed_translations(db).await?;
    let project_count = projects::Entity::find()
        .filter(projects::Column::Published.eq(true))
        .count(db)
        .await?;

    let chapter_rows = chapters::Entity::find()
        .filter(chapters::Column::VersionId.eq(version.id))
        .order_by_asc(chapters::Column::Position)
        .all(db)
        .await?;

    let ids: Vec<i32> = chapter_rows.iter().map(|chapter| chapter.id).collect();

    let block_rows = blocks::Entity::find()
        .filter(blocks::Column::ChapterId.is_in(ids))
        .filter(blocks::Column::Kind.is_in(TRANSLATABLE))
        .order_by_asc(blocks::Column::ChapterId)
        .order_by_asc(blocks::Column::Position)
        .all(db)
        .await?;

    let mut per_chapter: HashMap<i32, ChapterStat> = HashMap::new();

    for block in block_rows {
        let stat = per_chapter.entry(block.chapter_id).or_default();

        stat.total += 1;

        if reviewed.contains_key(&block.hash) {
            stat.done += 1;
        }

        if stat.title.is_none() && block.kind == "heading" {
            stat.title = Some(clean_title(&block.source));
        }
    }

    let mut lines = String::new();
    let mut total = 0;
    let mut done = 0;

    for chapter in &chapter_rows {
        let Some(stat) = per_chapter.get(&chapter.id) else {
            continue;
        };

        total += stat.total;
        done += stat.done;

        lines.push_str(&format!(
            "| `{}` | {} | {} / {} | {}% |\n",
            chapter.file_name,
            stat.title.as_deref().unwrap_or(""),
            stat.done,
            stat.total,
            percent(stat.done, stat.total),
        ));
    }

    let overall = percent(done, total);

    Ok(Some(format!(
        "<div dir=\"rtl\">\n\n# وضعیت ترجمه\n\n\
         این فایل را ربات انتشار از روی پایگاه داده می‌سازد؛ دستی ویرایشش نکنید.\n\
         فقط ترجمه‌های **بازبینی‌شده** شمرده می‌شوند، نه پیش‌نویس‌ها.\n\n\
         **پیشرفت کل:** `{}` {overall}٪ ({done} از {total} بخش)\n\n\
         **پروژه‌های عملی:** {project_count}\n\n\
         | فصل | عنوان | بازبینی‌شده | پیشرفت |\n\
         |---|---|---:|---:|\n\
         {lines}\n</div>\n",
        bar(overall),
    )))
}

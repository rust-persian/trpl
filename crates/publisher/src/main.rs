//! Writes the approved contributions into the repository, one commit each.
//!
//!   publisher baseline [--apply]   one-time snapshot of the database
//!   publisher publish  [--apply]   one commit per approved suggestion,
//!                                  then the deletions, then the reports
//!   publisher prune    [--apply]   removes what is in the repository but
//!                                  no longer in the database (run by hand)
//!
//! Without `--apply` nothing is written: it only shows what it would do.

mod content;
mod github;
mod queue;
mod removals;
mod stats;

use anyhow::{Context, Result, bail};
use content::{Files, ProjectDoc};
use entity::{project_suggestions, projects, repo_removals, users};
use github::{Config, GitHub, Head, Person};
use queue::{BookIndex, Item};
use sea_orm::{Database, DatabaseConnection, prelude::DateTimeWithTimeZone};
use std::collections::{BTreeMap, HashMap, HashSet};

const USAGE: &str = "usage: publisher <baseline|publish|prune> [--apply]";

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let apply = args.iter().any(|arg| arg == "--apply");

    match args.first().map(String::as_str) {
        Some("baseline") => baseline(apply).await,
        Some("publish") => publish(apply).await,
        Some("prune") => prune(apply).await,
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    }
}

async fn connect_db() -> Result<DatabaseConnection> {
    let url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;

    Ok(Database::connect(url).await?)
}

fn short(sha: &str) -> &str {
    sha.get(..7).unwrap_or(sha)
}

fn time_text(time: &DateTimeWithTimeZone) -> String {
    time.to_utc().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// (name, email) that GitHub links to the account of this user.
/// A user without a GitHub identity gets nothing, so nobody is credited
/// by mistake.
fn identity(user: &users::Model) -> Option<(String, String)> {
    let id = user.github_id?;
    let login = user.github_login.as_deref()?;

    Some((
        login.to_string(),
        format!("{id}+{login}@users.noreply.github.com"),
    ))
}

fn person_of(user: &users::Model, date: String) -> Option<Person> {
    let (name, email) = identity(user)?;

    Some(Person { name, email, date })
}

/// The person who deleted something. If that account is gone, the owner
/// stands in, so a deletion is never stuck.
fn removal_author(
    users: &HashMap<i32, users::Model>,
    actor_id: Option<i32>,
    date: String,
) -> Option<Person> {
    let by_actor = actor_id
        .and_then(|id| users.get(&id))
        .and_then(|user| person_of(user, date.clone()));

    by_actor.or_else(|| {
        users
            .values()
            .find(|user| user.role == "owner")
            .and_then(|user| person_of(user, date))
    })
}

// ---------- baseline ----------

async fn baseline(apply: bool) -> Result<()> {
    let db = connect_db().await?;
    let github = GitHub::connect(Config::from_env()?).await?;
    let head = github.head().await?;

    if github.exists("content", &head.commit).await? {
        bail!(
            "`content/` already exists in the repository: the baseline is only for the first time"
        );
    }

    let index = queue::load_index(&db).await?;
    let translations = queue::reviewed_translations(&db).await?;
    let projects = queue::projects_by_id(&db).await?;
    let users = queue::users_by_id(&db).await?;

    let owner = users
        .values()
        .find(|user| user.role == "owner")
        .context("there is no owner in the database")?;
    let author = person_of(owner, github::now())
        .context("the owner has no GitHub login yet: log in with GitHub once")?;

    let mut files: Files = Vec::new();
    let mut block_count = 0;

    for (name, order) in index.chapters() {
        let mut sections = Vec::new();
        let mut seen = HashSet::new();

        for hash in order {
            if !seen.insert(hash.as_str()) {
                continue;
            }

            let Some(body) = translations.get(hash) else {
                continue;
            };

            if let Err(error) = content::check_body(body) {
                println!("skipped block {hash}: {error}");
                continue;
            }

            sections.push((hash.clone(), body.trim().to_string()));
        }

        if sections.is_empty() {
            continue;
        }

        block_count += sections.len();
        files.push((
            content::translation_path(name)?,
            content::render_translation_file(name, &sections),
        ));
    }

    let chapter_files = files.len();

    for project in projects.values().filter(|project| project.published) {
        files.push((
            content::project_path(&project.slug)?,
            content::render_project(&ProjectDoc {
                slug: &project.slug,
                title: &project.title,
                summary: &project.summary,
                difficulty: &project.difficulty,
                prerequisites: &project.prerequisites,
                crates: &project.crates,
                body: &project.body,
            }),
        ));
    }

    println!(
        "baseline: {block_count} translated blocks in {chapter_files} chapter files, {} projects",
        projects
            .values()
            .filter(|project| project.published)
            .count()
    );
    println!("author of the commit: {}", author.name);

    if !apply {
        println!("nothing was written. Add --apply to commit it.");
        return Ok(());
    }

    let message = "content: export the current translations and projects\n\n\
                   A one-time snapshot of the database. From now on every change \
                   is a small commit with its own author.\n";

    let new_head = github.commit(&head, &files, message, &author).await?;

    println!("committed {}", short(&new_head.commit));

    Ok(())
}

// ---------- publish ----------

enum Plan {
    Files(Files),
    Skip(String),
}

/// What files an approved suggestion changes, from the state of the
/// repository at `head`.
async fn plan(
    github: &GitHub,
    head: &Head,
    index: &BookIndex,
    projects: &HashMap<i32, projects::Model>,
    item: &Item,
) -> Result<Plan> {
    match item {
        Item::Translation(suggestion) => {
            if let Err(error) = content::check_body(&suggestion.body) {
                return Ok(Plan::Skip(error.to_string()));
            }

            let names = index.files_for(&suggestion.block_hash);

            if names.is_empty() {
                return Ok(Plan::Skip(
                    "the block is not in the newest imported version of the book".to_string(),
                ));
            }

            let mut files: Files = Vec::new();

            for name in names {
                let path = content::translation_path(name)?;
                let current = github
                    .read_file(&path, &head.commit)
                    .await?
                    .unwrap_or_default();

                let mut sections = content::parse_translation_file(&current);
                content::upsert_section(
                    &mut sections,
                    index.order_of(name),
                    &suggestion.block_hash,
                    suggestion.body.trim(),
                );

                let text = content::render_translation_file(name, &sections);

                if text != current {
                    files.push((path, text));
                }
            }

            Ok(Plan::Files(files))
        }
        Item::Project(suggestion) => {
            let Some(project) = projects.get(&suggestion.project_id) else {
                return Ok(Plan::Skip("the project was deleted".to_string()));
            };

            // Skipped items stay in the queue: they go out after publishing.
            if !project.published {
                return Ok(Plan::Skip("the project is still a draft".to_string()));
            }

            let path = content::project_path(&project.slug)?;
            let text = content::render_project(&doc_of(&project.slug, suggestion));
            let current = github
                .read_file(&path, &head.commit)
                .await?
                .unwrap_or_default();

            if text == current {
                Ok(Plan::Files(Vec::new()))
            } else {
                Ok(Plan::Files(vec![(path, text)]))
            }
        }
    }
}

fn doc_of<'a>(slug: &'a str, suggestion: &'a project_suggestions::Model) -> ProjectDoc<'a> {
    ProjectDoc {
        slug,
        title: &suggestion.title,
        summary: &suggestion.summary,
        difficulty: &suggestion.difficulty,
        prerequisites: &suggestion.prerequisites,
        crates: &suggestion.crates,
        body: &suggestion.body,
    }
}

fn subject_of(item: &Item, files: &Files, projects: &HashMap<i32, projects::Model>) -> String {
    let id = item.id();

    match item {
        Item::Translation(_) => match files.as_slice() {
            [] => format!("translation: record suggestion #{id} (no change in files)"),
            [(path, _)] => format!(
                "translation: update {} (#{id})",
                path.trim_start_matches("content/translations/")
            ),
            many => format!("translation: update {} chapters (#{id})", many.len()),
        },
        Item::Project(suggestion) => {
            let slug = projects
                .get(&suggestion.project_id)
                .map_or("?", |project| project.slug.as_str());

            format!("project: update {slug} (#{id})")
        }
    }
}

async fn publish(apply: bool) -> Result<()> {
    let db = connect_db().await?;
    let github = GitHub::connect(Config::from_env()?).await?;
    let mut head = github.head().await?;

    if !github.exists("content/translations", &head.commit).await? {
        bail!("the repository has no `content/` yet: run `just baseline --apply` first");
    }

    let users = queue::users_by_id(&db).await?;

    // The order matters: first what was approved, then what was deleted
    // (so a deletion that came later wins), and the reports come last,
    // because they count what is in the repository now.
    publish_queue(&db, &github, &mut head, &users, apply).await?;
    remove_deleted(&db, &github, &mut head, &users, apply).await?;
    update_reports(&db, &github, &mut head, apply).await?;

    if !apply {
        println!("nothing was written. Add --apply to commit.");
    }

    Ok(())
}

/// One commit for each approved suggestion that is not in the repository.
async fn publish_queue(
    db: &DatabaseConnection,
    github: &GitHub,
    head: &mut Head,
    users: &HashMap<i32, users::Model>,
    apply: bool,
) -> Result<()> {
    let waiting = queue::load_queue(db).await?;

    if waiting.is_empty() {
        println!("no approved suggestion is waiting");
        return Ok(());
    }

    println!("{} approved suggestion(s) are waiting", waiting.len());

    let done = github.published().await?;
    let index = queue::load_index(db).await?;
    let projects = queue::projects_by_id(db).await?;

    for item in waiting {
        let key = item.key();

        if let Some(sha) = done.get(&key) {
            println!("{key}: already in the repository ({})", short(sha));

            if apply {
                queue::set_commit(db, item, sha).await?;
            }

            continue;
        }

        let author = item
            .author_id()
            .and_then(|id| users.get(&id))
            .and_then(|user| person_of(user, time_text(&item.decided_at())));

        let Some(author) = author else {
            println!("{key}: SKIPPED, the author has no GitHub identity (account deleted?)");
            continue;
        };

        let files = match plan(github, head, &index, &projects, &item).await? {
            Plan::Files(files) => files,
            Plan::Skip(reason) => {
                println!("{key}: SKIPPED, {reason}");
                continue;
            }
        };

        // Someone who saved their own work has no separate reviewer.
        let reviewer = item
            .reviewer_id()
            .and_then(|id| users.get(&id))
            .and_then(identity);

        let credit = if item.is_direct() {
            format!("Direct edit by {}.", author.name)
        } else if item.edited_by_reviewer() {
            format!(
                "Suggested by {}, edited by the reviewer before approval.",
                author.name
            )
        } else {
            format!("Suggested by {}.", author.name)
        };

        // `Co-authored-by` makes GitHub show (and count) the reviewer too.
        let mut trailers = String::new();

        if !item.is_direct()
            && let Some((name, email)) = &reviewer
        {
            trailers.push_str(&format!("Reviewed-by: {name} <{email}>\n"));

            if item.edited_by_reviewer() {
                trailers.push_str(&format!("Co-authored-by: {name} <{email}>\n"));
            }
        }

        let subject = subject_of(&item, &files, &projects);
        let message = format!("{subject}\n\n{credit}\n\nSuggestion-Id: {key}\n{trailers}");

        println!("{key}: {subject} - author {}", author.name);

        for (path, _) in &files {
            println!("    {path}");
        }

        if !apply {
            continue;
        }

        *head = github.commit(head, &files, &message, &author).await?;
        queue::set_commit(db, item, &head.commit).await?;

        println!("    committed {}", short(&head.commit));
    }

    Ok(())
}

// ---------- deleted things ----------

/// A translation that was written again after it was deleted is a new
/// translation: the old deletion must not remove it.
fn written_again(
    times: &HashMap<String, DateTimeWithTimeZone>,
    row: &repo_removals::Model,
) -> bool {
    times
        .get(&row.target)
        .is_some_and(|time| *time > row.created_at)
}

async fn finish(
    db: &DatabaseConnection,
    row: repo_removals::Model,
    sha: Option<&str>,
    apply: bool,
) -> Result<()> {
    if apply {
        queue::finish_removal(db, row, sha).await?;
    }

    Ok(())
}

/// Takes deleted translations and deleted or renamed projects out of the
/// repository. The decision is made from the state of the database now, so
/// something that exists again is never removed.
async fn remove_deleted(
    db: &DatabaseConnection,
    github: &GitHub,
    head: &mut Head,
    users: &HashMap<i32, users::Model>,
    apply: bool,
) -> Result<()> {
    let pending = queue::pending_removals(db).await?;

    if pending.is_empty() {
        return Ok(());
    }

    println!("{} deletion(s) are waiting", pending.len());

    let times = queue::translation_times(db).await?;
    let projects = queue::projects_by_id(db).await?;
    // Only published projects belong in the repository.
    let slugs: HashSet<&str> = projects
        .values()
        .filter(|project| project.published)
        .map(|project| project.slug.as_str())
        .collect();

    let mut by_actor: BTreeMap<Option<i32>, Vec<repo_removals::Model>> = BTreeMap::new();
    let mut project_rows: Vec<repo_removals::Model> = Vec::new();

    for row in pending {
        if row.kind == "project" {
            project_rows.push(row);
        } else {
            by_actor.entry(row.actor_id).or_default().push(row);
        }
    }

    // Translations: one commit for each person who deleted something.
    for (actor_id, rows) in by_actor {
        let hashes: HashSet<&str> = rows
            .iter()
            .filter(|row| !written_again(&times, row))
            .map(|row| row.target.as_str())
            .collect();

        let change = if hashes.is_empty() {
            removals::Change::default()
        } else {
            removals::translations(github, head, |hash| hashes.contains(hash)).await?
        };

        if change.is_empty() {
            println!(
                "translations: nothing to remove for {} deletion(s)",
                rows.len()
            );

            for row in rows {
                finish(db, row, None, apply).await?;
            }

            continue;
        }

        let date = rows
            .last()
            .map_or_else(github::now, |row| time_text(&row.created_at));
        let Some(author) = removal_author(users, actor_id, date) else {
            println!("translations: SKIPPED, nobody with a GitHub identity to credit");
            continue;
        };

        let count = hashes.len();
        let message = format!(
            "translation: remove {count} deleted block(s)\n\n\
             Deleted from the site by {}.\n",
            author.name
        );

        println!(
            "translations: remove {count} block(s) - author {}",
            author.name
        );

        for (path, _) in &change.files {
            println!("    change {path}");
        }
        for path in &change.deletions {
            println!("    delete {path}");
        }

        if !apply {
            continue;
        }

        *head = github
            .commit_changes(head, &change.files, &change.deletions, &message, &author)
            .await?;

        println!("    committed {}", short(&head.commit));

        for row in rows {
            finish(db, row, Some(&head.commit), apply).await?;
        }
    }

    // Projects: one commit for each removed file.
    for row in project_rows {
        let slug = row.target.clone();

        if slugs.contains(slug.as_str()) {
            println!("project {slug}: exists again, nothing to remove");
            finish(db, row, None, apply).await?;
            continue;
        }

        let change = match removals::project(github, head, &slug).await {
            Ok(change) => change,
            Err(error) => {
                println!("project {slug}: SKIPPED, {error}");
                finish(db, row, None, apply).await?;
                continue;
            }
        };

        if change.is_empty() {
            println!("project {slug}: not in the repository");
            finish(db, row, None, apply).await?;
            continue;
        }

        let Some(author) = removal_author(users, row.actor_id, time_text(&row.created_at)) else {
            println!("project {slug}: SKIPPED, nobody with a GitHub identity to credit");
            continue;
        };

        let message = format!(
            "project: remove {slug}\n\n\
             The project was deleted, unpublished or got a new slug. Done by {}.\n",
            author.name
        );

        println!("project {slug}: remove the file - author {}", author.name);

        if !apply {
            continue;
        }

        *head = github
            .commit_changes(head, &change.files, &change.deletions, &message, &author)
            .await?;

        println!("    committed {}", short(&head.commit));

        finish(db, row, Some(&head.commit), apply).await?;
    }

    Ok(())
}

// ---------- reports ----------

/// Keeps `CONTRIBUTORS.md` and `STATUS.md` up to date, in a commit of the bot.
async fn update_reports(
    db: &DatabaseConnection,
    github: &GitHub,
    head: &mut Head,
    apply: bool,
) -> Result<()> {
    let mut changed: Files = Vec::new();

    for (path, text) in stats::render(db).await? {
        let current = github.read_file(&path, &head.commit).await?;

        if current.as_deref() != Some(text.as_str()) {
            changed.push((path, text));
        }
    }

    if changed.is_empty() {
        return Ok(());
    }

    println!("reports changed:");

    for (path, _) in &changed {
        println!("    {path}");
    }

    if !apply {
        return Ok(());
    }

    let message = "docs: update the contributors and the status of the book\n\n\
                   Generated by the publisher from the database.\n";

    *head = github
        .commit(head, &changed, message, &github.bot())
        .await?;

    println!("    committed {}", short(&head.commit));

    Ok(())
}

// ---------- prune ----------

/// Compares the repository with the database and removes what exists only
/// in the repository: sections of translations that no longer exist, and
/// project files whose slug is not in the database. It is for the
/// deletions that happened before the removal queue existed.
async fn prune(apply: bool) -> Result<()> {
    let db = connect_db().await?;
    let github = GitHub::connect(Config::from_env()?).await?;
    let head = github.head().await?;

    let known: HashSet<String> = queue::translation_times(&db).await?.into_keys().collect();

    if known.is_empty() {
        bail!("the database has no translations: refusing to prune, it would delete everything");
    }

    let projects = queue::projects_by_id(&db).await?;
    // Only published projects belong in the repository.
    let slugs: HashSet<&str> = projects
        .values()
        .filter(|project| project.published)
        .map(|project| project.slug.as_str())
        .collect();

    let mut change = removals::translations(&github, &head, |hash| !known.contains(hash)).await?;

    if projects.is_empty() {
        println!("the database has no projects: project files are left alone");
    } else {
        change
            .deletions
            .extend(removals::unknown_projects(&github, &head, &slugs).await?);
    }

    if change.is_empty() {
        println!("the repository has nothing that the database does not have");
        return Ok(());
    }

    for (path, _) in &change.files {
        println!("change {path} (sections of deleted translations leave)");
    }
    for path in &change.deletions {
        println!("delete {path}");
    }

    if !apply {
        println!("nothing was written. Add --apply to commit it.");
        return Ok(());
    }

    let users = queue::users_by_id(&db).await?;
    let owner = users
        .values()
        .find(|user| user.role == "owner")
        .context("there is no owner in the database")?;
    let author = person_of(owner, github::now())
        .context("the owner has no GitHub login yet: log in with GitHub once")?;

    let message = "content: remove what is no longer in the database\n\n\
                   Sections of deleted translations and files of deleted projects.\n";

    let new_head = github
        .commit_changes(&head, &change.files, &change.deletions, message, &author)
        .await?;

    println!("committed {}", short(&new_head.commit));

    Ok(())
}

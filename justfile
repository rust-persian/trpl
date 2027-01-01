default:
    @just --list

dev:
    docker compose up -d --wait
    mprocs

migrate:
    sea-orm-cli migrate -d crates/migration up
    sea-orm-cli generate entity -o crates/entity/src --lib --entity-format dense

check:
    cargo fmt --all
    cargo clippy --workspace --all-targets -- -D warnings

import:
    docker compose up -d --wait
    cargo run -p importer

stop:
    docker compose down

# Tables worth backing up: hand-made content, people and their history.
# versions, chapters and blocks are rebuilt by `just import`; sessions are temporary.
backup_tables := "--table=translations --table=projects --table=users --table=translation_suggestions --table=project_suggestions --table=audit_log --table=repo_removals"

# A plain dump on this computer only (git-ignored). For a safe copy use `just backup-cloud`.
backup:
    docker compose up -d --wait
    mkdir -p backups
    docker compose exec -T db sh -c 'pg_dump -U "$POSTGRES_USER" -d "$POSTGRES_DB" --data-only {{backup_tables}} --column-inserts --on-conflict-do-nothing' > backups/data.sql.tmp
    mv backups/data.sql.tmp backups/data.sql

# An encrypted dump: the plain text never touches the disk.
# Result: backups/trpl-<time>.sql.age
backup-secure:
    #!/usr/bin/env bash
    set -euo pipefail
    docker compose up -d --wait
    mkdir -p backups
    out="backups/trpl-$(date -u +%Y%m%d-%H%M%S).sql.age"
    if ! docker compose exec -T db sh -c 'pg_dump -U "$POSTGRES_USER" -d "$POSTGRES_DB" --data-only {{backup_tables}} --column-inserts --on-conflict-do-nothing' | age -R scripts/age-recipients.txt -o "$out"; then
        rm -f "$out"
        echo "backup failed" >&2
        exit 1
    fi
    echo "saved: $out"

# Copies the encrypted files to the cloud. `copy` never deletes anything there.
backup-upload remote="trpl-backup:trpl-backups":
    rclone copy backups {{remote}} --include "*.age" --progress

# Encrypt, then upload.
backup-cloud: backup-secure backup-upload

fix-sequences:
    docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -v ON_ERROR_STOP=1' < scripts/fix-sequences.sql

# Restore a plain dump. Run `just migrate` (and `just import`) first.
restore file="backups/data.sql":
    docker compose up -d --wait
    docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -v ON_ERROR_STOP=1 --single-transaction' < {{file}}
    just fix-sequences

# Restore an encrypted dump.
# Example: just restore-secure ~/.config/age/trpl.key backups/trpl-20261222-040000.sql.age
restore-secure key file:
    #!/usr/bin/env bash
    set -euo pipefail
    docker compose up -d --wait
    age -d -i "{{key}}" "{{file}}" | docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -v ON_ERROR_STOP=1 --single-transaction'
    just fix-sequences
# The publisher writes approved contributions into the repository (content/).
# Without --apply it only shows what it would do.
# Example: just baseline --apply
baseline *args:
    docker compose up -d --wait
    cargo run -p publisher -- baseline {{args}}

publish *args:
    docker compose up -d --wait
    cargo run -p publisher -- publish {{args}}

# Removes from the repository what is no longer in the database
# (deleted translations, deleted projects). Run by hand, dry run by default.
prune *args:
    docker compose up -d --wait
    cargo run -p publisher -- prune {{args}}

# ---------- production (Docker + Caddy) ----------
prod_compose := "docker compose --project-directory . -f deploy/compose.yaml -f compose.prod.yaml"

# Builds the image and starts database, site and Caddy.
prod:
    {{prod_compose}} up -d --build --wait --remove-orphans

prod-logs:
    {{prod_compose}} logs -f web caddy

prod-stop:
    {{prod_compose}} stop

# Releases a version: just release v1.0.2
release version:
    #!/usr/bin/env bash
    set -euo pipefail
    v="{{version}}"
    [[ "$v" =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || { echo "use a version like v1.0.2" >&2; exit 1; }
    [ "$(git branch --show-current)" = main ] || { echo "switch to main first" >&2; exit 1; }
    [ -z "$(git status --porcelain)" ] || { echo "commit your changes first" >&2; exit 1; }
    git fetch origin main --tags
    [ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || { echo "main is not the same as origin/main: pull or push first" >&2; exit 1; }
    # Stops here when CHANGELOG.md has nothing for this version.
    bash .github/release-notes.sh "$v" > /dev/null
    git tag -a "$v" -m "Release $v"
    git push origin "$v"

# Translation with an AI model: prompt files per chapter, answers saved as drafts.
# Example: just translate export ch03-02-data-types
translate *args:
    docker compose up -d --wait
    cargo run -p translator -- {{args}}

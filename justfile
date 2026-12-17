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

backup:
    docker compose up -d --wait
    mkdir -p backups
    docker compose exec -T db sh -c 'pg_dump -U "$POSTGRES_USER" -d "$POSTGRES_DB" --data-only --table=translations --column-inserts --on-conflict-do-nothing' > backups/translations.sql.tmp
    mv backups/translations.sql.tmp backups/translations.sql

restore file="backups/translations.sql":
    docker compose up -d --wait
    docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB"' < {{file}}

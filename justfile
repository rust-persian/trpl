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
    docker compose exec -T db sh -c 'pg_dump -U "$POSTGRES_USER" -d "$POSTGRES_DB" --data-only --table=translations --table=projects --column-inserts --on-conflict-do-nothing' > backups/data.sql.tmp
    mv backups/data.sql.tmp backups/data.sql

restore file="backups/data.sql":
    docker compose up -d --wait
    docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -v ON_ERROR_STOP=1 --single-transaction' < {{file}}
    echo "SELECT setval(pg_get_serial_sequence('projects', 'id'), COALESCE(MAX(id), 1), MAX(id) IS NOT NULL) FROM projects;" | docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -v ON_ERROR_STOP=1'

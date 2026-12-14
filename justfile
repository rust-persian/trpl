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

stop:
    docker compose down

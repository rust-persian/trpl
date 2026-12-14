default:
    @just --list

dev:
    docker compose up -d --wait
    mprocs

migrate:
    sea-orm-cli migrate -d crates/migration up

check:
    cargo fmt --all
    cargo clippy --workspace --all-targets -- -D warnings

stop:
    docker compose down

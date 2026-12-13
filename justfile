default:
    @just --list

dev:
    docker compose up -d --wait
    mprocs

check:
    cargo fmt --all
    cargo clippy --workspace --all-targets -- -D warnings

stop:
    docker compose down

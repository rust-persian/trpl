# syntax=docker/dockerfile:1
# One image with every program of the project: web, migration, importer and
# publisher. GitHub Actions builds it; the server only downloads and runs it.

# ---------- stage 1: the tools the importer needs ----------
# Rarely changes, so its layers stay in the build cache.
FROM rust:1-trixie AS tools

# The book's own mdbook preprocessors. Its `book.toml` would start them with
# `cargo run`, so they are compiled here and the server needs no Rust.
RUN git clone --depth 1 https://github.com/rust-lang/book /book \
    && cargo install --locked --path /book/packages/mdbook-trpl \
       --bin mdbook-trpl-note --bin mdbook-trpl-listing --root /tools

# Same version as in README.md.
RUN curl -sSfL https://github.com/rust-lang/mdBook/releases/download/v0.5.1/mdbook-v0.5.1-x86_64-unknown-linux-gnu.tar.gz \
    | tar -xz -C /tools/bin

# ---------- stage 2: our programs ----------
FROM rust:1-trixie AS build
WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

RUN cargo build --release --locked -p web -p importer -p publisher -p migration

# ---------- stage 3: run ----------
FROM debian:trixie-slim
# git: the importer fetches the book. curl: the health check.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl git \
    && rm -rf /var/lib/apt/lists/*

COPY --from=tools /tools/bin/ /usr/local/bin/
COPY --from=build /src/target/release/web /src/target/release/importer \
     /src/target/release/publisher /src/target/release/migration /usr/local/bin/

WORKDIR /app
COPY static ./static
# The importer writes the book here (a volume), so it must own the folder.
RUN install -d -o 10001 -g 10001 /app/upstream

# Use the compiled preprocessors instead of `cargo run`.
ENV MDBOOK_PREPROCESSOR__TRPL_NOTE__COMMAND=mdbook-trpl-note \
    MDBOOK_PREPROCESSOR__TRPL_LISTING__COMMAND=mdbook-trpl-listing \
    HOME=/tmp

# Not root: a bug in a program cannot change the system.
USER 10001
EXPOSE 3000
CMD ["web"]

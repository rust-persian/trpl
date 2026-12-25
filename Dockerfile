# syntax=docker/dockerfile:1

# ---------- stage 1: build ----------
FROM rust:1-trixie AS build
WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

# The two caches make the next builds much faster. A cache is not part of
# the image, so the binary is copied out in the same step.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p web && cp target/release/web /usr/local/bin/web

# ---------- stage 2: run ----------
FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=build /usr/local/bin/web /usr/local/bin/web
COPY static ./static

# Not root: a bug in the server cannot change the system.
USER 10001
EXPOSE 3000
CMD ["web"]

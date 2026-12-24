#!/usr/bin/env bash
# Writes the approved contributions into the repository (one commit each),
# then tells the monitor. Any failing step stops the script, so the monitor
# is NOT pinged and you get a message.
set -euo pipefail

cd "$(dirname "$0")/.."

docker compose up -d --wait
cargo run --release --quiet -p publisher -- publish --apply

if [ -n "${PUBLISH_HEALTHCHECK_URL:-}" ]; then
    curl -fsS -m 10 --retry 3 -o /dev/null "$PUBLISH_HEALTHCHECK_URL"
fi

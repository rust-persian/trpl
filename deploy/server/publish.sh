#!/usr/bin/env bash
# Writes the approved contributions into the repository (cron, every 15 minutes).
set -euo pipefail
cd "$(dirname "$0")"

# A slow run must not overlap with the next one.
exec 9> .publish.lock
flock -n 9 || exit 0

[ -f hooks.env ] && . ./hooks.env
export IMAGE_TAG="$(cat image-tag)"

docker compose run --rm -T publisher

if [ -n "${PUBLISH_HEALTHCHECK_URL:-}" ]; then
    curl -fsS -m 10 --retry 3 -o /dev/null "$PUBLISH_HEALTHCHECK_URL"
fi

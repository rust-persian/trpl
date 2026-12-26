#!/usr/bin/env bash
# Loads a plain SQL dump made by `just backup`. Run it after the `prepare` task
# and before the first `deploy`.
#   bash restore.sh backups/data.sql
set -euo pipefail
cd "$(dirname "$0")"

file="${1:?usage: bash restore.sh <file.sql>}"
export IMAGE_TAG="$(cat image-tag)"

psql_in_db='psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -v ON_ERROR_STOP=1'

docker compose up -d --wait db
docker compose exec -T db sh -c "$psql_in_db --single-transaction" < "$file"
docker compose exec -T db sh -c "$psql_in_db" < fix-sequences.sql
echo "restored: $file"

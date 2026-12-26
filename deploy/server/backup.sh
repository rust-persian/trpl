#!/usr/bin/env bash
# Daily encrypted backup (cron): dump -> encrypt -> upload -> prune -> ping.
set -euo pipefail
cd "$(dirname "$0")"
umask 077

[ -f hooks.env ] && . ./hooks.env
export IMAGE_TAG="$(cat image-tag)"

remote="${BACKUP_REMOTE:-trpl-backup:trpl-backups}"
keep_days="${BACKUP_KEEP_DAYS:-60}"
out="backups/trpl-$(date -u +%Y%m%d-%H%M%S).sql.age"

# Same tables as `backup_tables` in the justfile: hand-made content and people.
tables="--table=translations --table=projects --table=users --table=translation_suggestions --table=project_suggestions --table=audit_log --table=repo_removals"

mkdir -p backups
if ! docker compose exec -T db sh -c "pg_dump -U \"\$POSTGRES_USER\" -d \"\$POSTGRES_DB\" --data-only $tables --column-inserts --on-conflict-do-nothing" \
    | age -R age-recipients.txt -o "$out"; then
    rm -f "$out"
    echo "backup failed" >&2
    exit 1
fi

rclone copy backups "$remote" --include "*.age"
# Old files are deleted only after today's upload worked.
rclone delete "$remote" --include "*.age" --min-age "${keep_days}d"
find backups -name '*.sql.age' -mtime "+${keep_days}" -delete

if [ -n "${HEALTHCHECK_URL:-}" ]; then
    curl -fsS -m 10 --retry 3 -o /dev/null "$HEALTHCHECK_URL"
fi

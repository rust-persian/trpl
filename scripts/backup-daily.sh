#!/usr/bin/env bash
# Daily encrypted backup: dump -> encrypt -> upload -> prune old files -> tell the monitor.
# Any failing step stops the script, so the monitor is NOT pinged and you get an email.
set -euo pipefail

cd "$(dirname "$0")/.."

REMOTE="${BACKUP_REMOTE:-trpl-backup:trpl-backups}"
KEEP_DAYS="${BACKUP_KEEP_DAYS:-60}"

just backup-secure
just backup-upload "$REMOTE"

# Old files are deleted only after today's upload worked, so if backups
# ever stop, nothing is deleted either.
rclone delete "$REMOTE" --include "*.age" --min-age "${KEEP_DAYS}d"
find backups -name '*.sql.age' -mtime "+${KEEP_DAYS}" -delete

if [ -n "${HEALTHCHECK_URL:-}" ]; then
    curl -fsS -m 10 --retry 3 -o /dev/null "$HEALTHCHECK_URL"
fi

echo "backup finished"

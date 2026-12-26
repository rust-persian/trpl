#!/usr/bin/env bash
# Schedules the publisher and the daily backup. Safe to run again.
set -euo pipefail
dir="$(cd "$(dirname "$0")" && pwd)"
mark="# trpl"

{
    crontab -l 2>/dev/null | grep -v "$mark" || true
    echo "*/15 * * * * bash $dir/publish.sh >> $dir/publish.log 2>&1 $mark"
    echo "30 3 * * * bash $dir/backup.sh >> $dir/backup.log 2>&1 $mark"
    # Logs start again every month, so they never fill the disk.
    echo "0 0 1 * * truncate -s 0 $dir/publish.log $dir/backup.log $mark"
} | crontab -

crontab -l

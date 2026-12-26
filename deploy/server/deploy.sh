#!/usr/bin/env bash
# Runs on the server; the deploy workflow calls it.
#   bash deploy.sh <version> <deploy|prepare|import>
# The version `current` means the one that is deployed now.
set -euo pipefail
cd "$(dirname "$0")"
umask 077

tag="${1:?image tag is missing}"
task="${2:-deploy}"
if [ "$tag" = current ]; then
    [ -f image-tag ] || { echo "nothing is deployed yet" >&2; exit 1; }
    tag="$(cat image-tag)"
fi
export IMAGE_TAG="$tag"

[ -f .env ] || { echo "~/trpl/.env is missing (see env.example)" >&2; exit 1; }

docker compose pull --quiet db caddy web
docker compose up -d --wait db

case "$task" in
    import)
        docker compose run --rm importer
        ;;
    prepare)
        # First installation: tables and book, but the site stays off,
        # so the old data can be restored into an empty database.
        docker compose run --rm migrate
        docker compose run --rm importer
        ;;
    deploy)
        # A safety copy before the tables change.
        mkdir -p backups
        docker compose exec -T db sh -c 'pg_dump -U "$POSTGRES_USER" -d "$POSTGRES_DB"' \
            | gzip > backups/before-deploy.sql.gz
        docker compose run --rm migrate
        docker compose up -d --wait --remove-orphans
        # A changed Caddyfile does not restart the container, so reload it.
        docker compose exec -T caddy caddy reload --config /etc/caddy/Caddyfile
        ;;
    *)
        echo "unknown task: $task" >&2
        exit 2
        ;;
esac

# The scheduled scripts use the same version as the site.
echo "$tag" > image-tag
# Old versions would fill the disk. They can be downloaded again.
docker image prune -af --filter "until=168h" > /dev/null
echo "done: $task ($tag)"

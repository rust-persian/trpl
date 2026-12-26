#!/usr/bin/env bash
# Writes the notes of a release from CHANGELOG.md.
#   bash .github/release-notes.sh v0.1.0
# It fails when the changelog has nothing for this version, so the same script
# is also the check before a release.
#
# A final version (v0.1.0) needs:       ## [0.1.0] - 2027-02-27
# A pre-release (v0.1.0-rc.1) may use:  ## [Unreleased]
set -euo pipefail

tag="${1:?version is missing}"
version="${tag#v}"
repo="${GITHUB_REPOSITORY:-rust-persian/trpl}"

# The files of the tag. Before the tag exists (`just release`): of HEAD.
if git rev-parse -q --verify "refs/tags/$tag" > /dev/null; then
    ref="refs/tags/$tag"
else
    ref=HEAD
fi

changelog="$(git show "$ref:CHANGELOG.md")"

# The lines under "## [name]", up to the next version or the links at the end.
section() {
    awk -v head="## [$1]" '
        index($0, head) == 1 { on = 1; next }
        on && (/^## / || /^\[[^]]+\]: /) { exit }
        on { print }
    ' <<< "$changelog" | sed '/./,$!d'
}

notes="$(section "$version")"

if [ -z "$notes" ] && [[ "$version" == *-* ]]; then
    notes="$(section Unreleased)"
elif [[ "$version" != *-* ]]; then
    if ! grep -qE "^## \[${version//./\\.}\] - [0-9]{4}-[0-9]{2}-[0-9]{2}$" <<< "$changelog"; then
        echo "CHANGELOG.md needs this line: ## [$version] - YYYY-MM-DD" >&2
        exit 1
    fi
fi

# A section with only headings has no real content.
if ! grep -q '^- ' <<< "$notes"; then
    echo "CHANGELOG.md has no changes for $version" >&2
    exit 1
fi

# The newest final version before this one (pre-releases are skipped).
previous=$(git tag --merged "$ref" --list 'v*' --sort=-version:refname \
    | { grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' || true; } \
    | { grep -vxF "$tag" || true; } | sed -n 1p)

echo "نسخه‌ی **$tag** منتشر شد و روی سایت قرار گرفت."
echo
echo "Docker image: \`ghcr.io/$repo:$tag\`"
echo
echo "$notes"

if [ -n "$previous" ]; then
    # Commits of translators and the bot: only counted.
    content=$(git log --no-merges --format='%s' "$previous..$ref" \
        | grep -cE '^(translation|content|project):' || true)
    if [ "$content" -gt 0 ]; then
        printf '\n### 📚 ترجمه و پروژه‌ها\n\n%s کامیت محتوایی از مترجمان و ربات.\n' "$content"
    fi
    printf '\n**همه‌ی تغییرها:** https://github.com/%s/compare/%s...%s\n' "$repo" "$previous" "$tag"
fi

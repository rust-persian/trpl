#!/usr/bin/env bash
# Writes the notes of a release from the commit messages since the version
# before it.   bash .github/release-notes.sh v1.0.2
set -euo pipefail

tag="${1:?version is missing}"
repo="${GITHUB_REPOSITORY:-rust-persian/trpl}"

# The newest final version before this one (pre-releases are skipped).
previous=$(git tag --merged "$tag^" --list 'v*' --sort=-version:refname \
    | { grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' || true; } | sed -n 1p)

echo "نسخه‌ی **$tag** منتشر شد و روی سایت قرار گرفت."
echo
echo "Docker image: \`ghcr.io/$repo:$tag\`"

if [ -z "$previous" ]; then
    echo
    echo "این نخستین انتشار رسمی سایت است."
    exit 0
fi

breaking=() features=() fixes=() improvements=() docs=() others=()
content=0

while IFS=$'\t' read -r hash subject; do
    line="- $subject ($hash)"
    case "$subject" in
        # Commits of translators and the bot: only counted.
        translation:* | content:* | project:* | "docs: update the contributors"*)
            content=$((content + 1)) ;;
        *'!:'*) breaking+=("$line") ;;
        feat:* | feat\(*) features+=("$line") ;;
        fix:* | fix\(*) fixes+=("$line") ;;
        perf:* | perf\(*| refactor:* | refactor\(* | style:* | style\(*) improvements+=("$line") ;;
        docs:* | docs\(*) docs+=("$line") ;;
        *) others+=("$line") ;;
    esac
done < <(git log --no-merges --format='%h%x09%s' "$previous..$tag")

section() {
    local title="$1"
    shift
    [ "$#" -eq 0 ] && return 0
    printf '\n### %s\n\n' "$title"
    printf '%s\n' "$@"
}

section "⚠️ تغییرهای ناسازگار" "${breaking[@]}"
section "✨ ویژگی‌های تازه" "${features[@]}"
section "🐛 رفع اشکال" "${fixes[@]}"
section "♻️ بهبودها" "${improvements[@]}"
section "📝 مستندات" "${docs[@]}"
section "🔧 نگه‌داری" "${others[@]}"

if [ "$content" -gt 0 ]; then
    printf '\n### 📚 ترجمه و پروژه‌ها\n\n%s کامیت محتوایی از مترجمان و ربات.\n' "$content"
fi

printf '\n**همه‌ی تغییرها:** https://github.com/%s/compare/%s...%s\n' "$repo" "$previous" "$tag"

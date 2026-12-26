#!/usr/bin/env bash
# Says what a review of several pull requests needs before any diff is read: the state of each,
# how many lines there are to read, whether a note is kept, and the files two of them change.
# With no number, every open one but drafts and the release. It changes nothing on GitHub.
# Usage: queue.sh [<pull request number>...]
set -euo pipefail

repo=${ENCRUST_REPO:-vvvlladimir/Encrust}
root=$(cd "$(dirname "$0")/../../.." && pwd)
notes=$root/local-docs/reviews
cd "$root"

for n in "$@"; do
  [[ $n =~ ^[0-9]+$ ]] || { echo "not a pull request number: $n" >&2; exit 2; }
done
if [ $# -eq 0 ]; then
  # shellcheck disable=SC2046
  set -- $(gh pr list --repo "$repo" --limit 100 --json number,isDraft,headRefName --jq \
    '.[] | select((.isDraft or (.headRefName | startswith("release-please--"))) | not) | .number')
  [ $# -gt 0 ] || { echo 'no pull request waits'; exit 0; }
fi

"$root/.claude/skills/merge-prs/train.sh" state "$@"

files=$(mktemp)
trap 'rm -f "$files"' EXIT
echo
for n in "$@"; do
  ref=refs/train/pr-$n
  head=$(git rev-parse "$ref")
  note=none
  if [ -s "$notes/$n.md" ]; then
    read -r _ kept <"$notes/$n.md" || true
    note="of ${kept:-an unknown commit}"
    [ "${kept:-}" != "$head" ] || note=current
  fi
  lines=$(git diff --numstat "origin/main...$ref" -- . ':!Cargo.lock' ':!*.png' |
    awk '{ sum += $1 + $2 } END { print sum + 0 }')
  echo "#$n lines to read: $lines, head: $head, note: $note"
  git diff --name-only "origin/main...$ref" | sed "s/^/$n /" >>"$files"
done

echo
echo 'files changed by more than one:'
awk '{ n = $1; sub(/^[^ ]+ /, ""); by[$0] = by[$0] " #" n; count[$0]++ }
  END { for (f in by) if (count[f] > 1) print "  " f ":" by[f] }' "$files" | sort

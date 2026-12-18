#!/usr/bin/env bash
# Lists every pull request, issue and discussion a release may owe to someone else, one per line:
# kind, number, state, author, others who commented, how it was found, title. Reads only.
# Usage: credits.sh <previous-tag> [ref], ref being the new tag or, before there is one, HEAD.
set -euo pipefail

repo=${ENCRUST_REPO:-vvvlladimir/Encrust}
owner=${repo%%/*}
previous=$1
ref=${2:-HEAD}
since=$(TZ=UTC git log -1 --date=format-local:%Y-%m-%dT%H:%M:%SZ --format=%cd "$previous")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

numbers() {
  { grep -oE '(^|[^[:alnum:]/])#[0-9]+|/(discussions|issues|pull)/[0-9]+' || true; } |
    { grep -oE '[0-9]+$' || true; } | sort -un
}

# An issue and a pull request answer at issues/<n>; a discussion has an address of its own.
look_up() {
  local number=$1 found=$2 path=issues others
  if ! gh api "repos/$repo/issues/$number" >"$work/$number.json" 2>/dev/null; then
    path=discussions
    if ! gh api "repos/$repo/discussions/$number" >"$work/$number.json" 2>"$work/$number.err"; then
      echo "not read: #$number ($found): $(head -n 1 "$work/$number.err")" >&2
      rm -f "$work/$number.json"
      return 0
    fi
  fi
  others=$(gh api --paginate "repos/$repo/$path/$number/comments?per_page=100" \
    --jq '.[] | select(.user.type != "Bot") | .user.login // "ghost"' | sort -u | paste -sd, -)
  jq -r --arg path "$path" --arg found "$found" --arg others "$others" --arg owner "$owner" '
    (if .user.type == "Bot" then "bot" else .user.login // "ghost" end) as $author
    | ($others | split(",") - [$owner, $author, ""]) as $others
    | select(($author != $owner and $author != "bot") or $others != [])
    | [(if .pull_request then "pull" elif $path == "issues" then "issue" else "discussion" end),
       .number, (if .pull_request.merged_at then "merged" else .state_reason // .state end),
       $author, ($others | join(",") | if . == "" then "-" else . end), $found,
       (.title | gsub("[\t\r\n]"; " "))] | @tsv' "$work/$number.json" >"$work/$number.row"
}

# Eight at a time; a number already looked up keeps the way it was found first.
look_up_all() {
  local found=$1 number running=0
  while read -r number; do
    [ ! -e "$work/$number.seen" ] || continue
    : >"$work/$number.seen"
    look_up "$number" "$found" </dev/null &
    running=$((running + 1))
    [ $((running % 8)) -ne 0 ] || wait
  done
  wait
}

git log --perl-regexp --author='^(?!.*\[bot\])' --format=%B "$previous..$ref" | numbers >"$work/commits"
look_up_all "a commit" <"$work/commits"

gh api --paginate "repos/$repo/issues?state=closed&since=$since&per_page=100" --jq \
  ".[] | select(.closed_at >= \"$since\")
   | select(.pull_request.merged_at or .state_reason == \"completed\") | .number" >"$work/closed"
look_up_all "closed since $previous" <"$work/closed"

# The maintainer's own issue often restates somebody's discussion: follow what it names.
for body in "$work"/*.json; do
  [ "$(jq -r '.user.login' "$body")" = "$owner" ] || continue
  jq -r '.body // ""' "$body" | numbers >"$work/named"
  look_up_all "named in #$(jq -r .number "$body")" <"$work/named"
done

gh api --paginate "repos/$repo/discussions?per_page=100" --jq \
  ".[] | select(.updated_at >= \"$since\")
   | select(.user.type != \"Bot\" or .comments > 0) | .number" >"$work/talked"
look_up_all "named nowhere, active since $previous" <"$work/talked"

cat "$work"/*.row | sort -t "$(printf '\t')" -k4,4 -k2,2n

git log --format='%(trailers:key=Co-authored-by,valueonly)' "$previous..$ref" |
  { grep -viE '^$|\[bot\]|anthropic' || true; } | sort -u | sed "s/^/co-author$(printf '\t')/"

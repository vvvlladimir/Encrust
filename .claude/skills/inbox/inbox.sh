#!/usr/bin/env bash
# Lists the issues and discussions whose last word is not the maintainer's, one per line:
# kind, number, time of that word, who wrote it, title, URL. Reads only.
# Usage: inbox.sh [done-file], a file of "<kind> <number> <time>" lines that need no answer.
set -euo pipefail

repo=${ENCRUST_REPO:-vvvlladimir/Encrust}
owner=${repo%%/*}
done_file=${1:-/dev/null}
[ -e "$done_file" ] || done_file=/dev/null

threads() {
  gh api --paginate "repos/$repo/$1" --jq \
    '.[] | select(.pull_request | not) | select(.comments > 0 or .user.type != "Bot")
     | [.number, .comments, .created_at, .user.login, (.title | gsub("[\t\r\n]"; " ")), .html_url] | @tsv'
}

last_word() {
  gh api --paginate "repos/$repo/$1/$2/comments?per_page=100" \
    --jq '.[] | select(.user.type != "Bot") | [.created_at, (.user.login // "ghost")] | @tsv' |
    sort | tail -n 1
}

list() {
  local kind=$1 path=$2 found
  found=$(threads "$path?per_page=100&state=open")
  [ -n "$found" ] || return 0
  while IFS=$'\t' read -r number comments at who title url; do
    if [ "$comments" -gt 0 ]; then
      local last
      last=$(last_word "$path" "$number")
      [ -z "$last" ] || IFS=$'\t' read -r at who <<<"$last"
    fi
    [ "$who" != "$owner" ] || continue
    ! grep -qxF "$kind $number $at" "$done_file" || continue
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$kind" "$number" "$at" "$who" "$title" "$url"
  done <<<"$found"
}

list issue issues
list discussion discussions

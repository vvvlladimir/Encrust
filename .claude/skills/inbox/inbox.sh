#!/usr/bin/env bash
# Lists the issues, discussions and pull requests whose last word is not the maintainer's, one
# per line: kind, number, time of that word, who wrote it, title, URL. Reads only.
# A push to a pull request is a word too; the release pull request is left out.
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

print_waiting() {
  local kind=$1 number=$2 at=$3 who=$4 title=$5 url=$6
  [ "$who" != "$owner" ] || return 0
  ! grep -qxF "$kind $number $at" "$done_file" || return 0
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$kind" "$number" "$at" "$who" "$title" "$url"
}

# Each job is waited for by itself, so that one failing fails the script.
wait_all() {
  local pid
  for pid in $jobs; do wait "$pid"; done
  jobs=''
}

# Runs a command beside the others, five at a time in each list.
beside() {
  "$@" &
  jobs="$jobs $!"
  [ "$(wc -w <<<"$jobs")" -lt 5 ] || wait_all
}

thread() {
  local kind=$1 path=$2 number=$3 comments=$4 at=$5 who=$6 title=$7 url=$8 last
  if [ "$comments" -gt 0 ]; then
    last=$(last_word "$path" "$number")
    [ -z "$last" ] || IFS=$'\t' read -r at who <<<"$last"
  fi
  print_waiting "$kind" "$number" "$at" "$who" "$title" "$url"
}

list() {
  local kind=$1 path=$2 found jobs=''
  found=$(threads "$path?per_page=100&state=open")
  [ -n "$found" ] || return 0
  while IFS=$'\t' read -r number comments at who title url; do
    beside thread "$kind" "$path" "$number" "$comments" "$at" "$who" "$title" "$url"
  done <<<"$found"
  wait_all
}

# `set -e` does not reach into `$(...)`, so each read says itself that it failed.
last_pull_word() {
  local number=$1 author=$2 pushes reviews notes talk
  pushes=$(gh api --paginate "repos/$repo/pulls/$number/commits?per_page=100" |
    jq -r --arg author "$author" '.[] | [.commit.committer.date, (.author.login // $author)] | @tsv') || return 1
  reviews=$(gh api --paginate "repos/$repo/pulls/$number/reviews?per_page=100" --jq \
    '.[] | select(.user.type != "Bot" and .submitted_at) | [.submitted_at, (.user.login // "ghost")] | @tsv') || return 1
  notes=$(last_word pulls "$number") || return 1
  talk=$(last_word issues "$number") || return 1
  printf '%s\n' "$pushes" "$reviews" "$notes" "$talk" | sort | tail -n 1
}

pull() {
  local number=$1 author=$2 title=$3 url=$4 last at who
  last=$(last_pull_word "$number" "$author")
  IFS=$'\t' read -r at who <<<"$last"
  print_waiting pr "$number" "$at" "$who" "$title" "$url"
}

list_pulls() {
  local found jobs=''
  found=$(gh api --paginate "repos/$repo/pulls?per_page=100&state=open" --jq \
    '.[] | select(.head.ref | startswith("release-please--") | not)
     | [.number, (.user.login // "ghost"), (.title | gsub("[\t\r\n]"; " ")), .html_url] | @tsv')
  [ -n "$found" ] || return 0
  while IFS=$'\t' read -r number author title url; do
    beside pull "$number" "$author" "$title" "$url"
  done <<<"$found"
  wait_all
}

jobs=''
beside list issue issues
beside list discussion discussions
beside list_pulls
wait_all

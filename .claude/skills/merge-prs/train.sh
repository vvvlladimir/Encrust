#!/usr/bin/env bash
# Lands several pull requests on one CI run: their squashes are stacked on main without a
# checkout, the last tree is checked on GitHub, then each is merged while main matches the stack.
# Usage: train.sh state <n>... | reviewed <n>... | build <n>... | check | wait | land
set -euo pipefail

repo=${ENCRUST_REPO:-vvvlladimir/Encrust}
root=$(cd "$(dirname "$0")/../../.." && pwd)
notes=$root/local-docs/merge
train=$notes/train
branch=ci/merge-train
credit='co-authored-by:.*(claude|anthropic|copilot|chatgpt|openai|codex|cursor)|generated (with|by) .*(claude|copilot|chatgpt|codex|cursor)|noreply@anthropic|^prompt:'
cd "$root"
mkdir -p "$notes"

die() {
  echo "stopped: $1" >&2
  exit 1
}

numbers() {
  [ $# -gt 0 ] || die 'no pull request number given'
  local n
  for n in "$@"; do [[ $n =~ ^[0-9]+$ ]] || die "not a pull request number: $n"; done
}

head_ref() { echo "refs/train/pr-$1"; }

fetch() {
  local n specs=(+refs/heads/main:refs/remotes/origin/main)
  for n in "$@"; do specs+=("+refs/pull/$n/head:$(head_ref "$n")"); done
  git fetch --quiet origin "${specs[@]}"
}

# Prints why a pull request may not land, or nothing.
blocked() {
  gh pr view "$1" --repo "$repo" --json \
    state,isDraft,baseRefName,headRefName,reviewDecision,statusCheckRollup,files 2>/dev/null |
    jq -r '[
      (select(.state != "OPEN") | "it is " + (.state | ascii_downcase)),
      (select(.isDraft) | "it is a draft"),
      (select(.baseRefName != "main") | "its base is " + .baseRefName),
      (select(.headRefName | startswith("release-please--")) | "it is the release"),
      (select(.reviewDecision == "CHANGES_REQUESTED") | "a review asks for changes"),
      (select(any(.files[]; .path | startswith(".github/"))) | "it changes .github, land it by hand"),
      (select(any(.statusCheckRollup[]; .name == "cla" and .conclusion == "SUCCESS") | not) | "the CLA check has not passed"),
      (.statusCheckRollup[] | select((.conclusion // .state) as $c
        | ["FAILURE", "ERROR", "TIMED_OUT", "ACTION_REQUIRED", "STARTUP_FAILURE"] | index($c)) | "failed: " + (.name // .context))
    ] | unique | join("; ")'
}

state() {
  numbers "$@"
  fetch "$@"
  local n ref base seen unread
  for n in "$@"; do
    ref=$(head_ref "$n")
    base=$(git merge-base origin/main "$ref")
    seen=$(cat "$notes/$n.reviewed" 2>/dev/null || true)
    unread="git diff origin/main...$ref"
    if [ "$seen" = "$(git rev-parse "$ref")" ]; then
      unread='nothing'
    elif [ -n "$seen" ] && git merge-base --is-ancestor "$seen" "$ref" 2>/dev/null; then
      unread="git diff $seen $ref"
    fi
    echo "#$n $(gh pr view "$n" --repo "$repo" --json title --jq .title 2>/dev/null)"
    echo "  size: $(git diff --shortstat "$base" "$ref")"
    echo "  behind main: $(git rev-list --count "$ref..origin/main"), conflicts: $(
      git merge-tree --write-tree --name-only --no-messages origin/main "$ref" | tail -n +2 | paste -sd ' ' -
    )"
    echo "  blocked: $(blocked "$n")"
    echo "  to read: $unread"
    echo "  message: $([ -s "$notes/$n.md" ] && echo written || echo "missing, $notes/$n.md")"
  done
}

reviewed() {
  numbers "$@"
  local n
  for n in "$@"; do git rev-parse --verify "$(head_ref "$n")" >"$notes/$n.reviewed"; done
}

# The people who wrote the commits, named only when there is more than one; of a person's two
# addresses, the one GitHub gives out.
people() {
  git log --no-merges --format='Co-authored-by: %an <%ae>%n%(trailers:key=Co-authored-by)' \
    "origin/main..$1" | sed -E 's/^co-authored-by:/Co-authored-by:/I' |
    grep -E '^Co-authored-by:' | grep -viE "$credit|\[bot\]" | sort -u |
    awk -F ' <' '!($1 in line) { order[++count] = $1 }
      !($1 in line) || /@users\.noreply\.github\.com>/ { line[$1] = $0 }
      END { if (count > 1) for (i = 1; i <= count; i++) print line[order[i]] }' || true
}

check_message() {
  local file=$notes/$1.md
  [ -s "$file" ] || die "#$1 has no message at $file"
  head -n 1 "$file" | grep -qE '^(feat|fix|docs|chore|refactor|perf|test|ci|build|style|revert)(\([^)]+\))?!?: .+' ||
    die "#$1: the first line of its message is not a Conventional Commit"
  [ -z "$(sed -n 2p "$file")" ] || die "#$1: the second line of its message is not empty"
  ! grep -qiE "$credit" "$file" || die "#$1: its message credits a tool"
}

build() {
  numbers "$@"
  fetch "$@"
  local n ref why tree tip out
  tip=$(git rev-parse origin/main)
  out=$(mktemp)
  echo "base $tip" >"$out"
  for n in "$@"; do
    ref=$(head_ref "$n")
    why=$(blocked "$n")
    [ -z "$why" ] || { echo "left out #$n: $why"; continue; }
    [ "$(cat "$notes/$n.reviewed" 2>/dev/null)" = "$(git rev-parse "$ref")" ] ||
      { echo "left out #$n: its last commit has not been reviewed"; continue; }
    check_message "$n"
    if ! tree=$(git merge-tree --write-tree --name-only --no-messages "$tip" "$ref"); then
      echo "left out #$n: conflicts in $(tail -n +2 <<<"$tree" | paste -sd ' ' -)"
      continue
    fi
    [ "$tree" != "$(git rev-parse "$tip^{tree}")" ] || { echo "left out #$n: it changes nothing"; continue; }
    tip=$(git commit-tree "$tree" -p "$tip" -m "train: #$n")
    echo "pr $n $(git rev-parse "$ref") $tip" >>"$out"
    echo "aboard #$n"
  done
  grep -q '^pr ' "$out" || die 'nothing is left to land'
  mv "$out" "$train"
  git update-ref refs/train/tip "$tip"
}

# Whether the stack changes lines that only the platform compiles.
touches() {
  git diff "$(awk '$1 == "base" { print $2 }' "$train")" refs/train/tip -- '*.rs' '*.toml' |
    grep -E '^[+-]' | grep -E "$1" >/dev/null && echo true || echo false
}

check() {
  [ -s "$train" ] || die 'no train is built'
  local mac windows tip run='' try
  mac=$(touches 'target_os = "macos"|objc2')
  windows=$(touches 'target_os = "windows"|cfg\(.*windows|windows-sys')
  tip=$(git rev-parse refs/train/tip)
  git push --quiet --force origin "$tip:refs/heads/$branch"
  gh workflow run ci.yml --repo "$repo" --ref "$branch" -f linux=true -f "macos=$mac" \
    -f "windows=$windows" -f web=false -f msrv=false >/dev/null 2>&1 || die 'the run was not started'
  for try in 1 2 3 4 5 6 7 8 9 10 11 12; do
    sleep 5
    run=$(gh run list --repo "$repo" --workflow ci.yml --branch "$branch" --limit 10 \
      --json databaseId,headSha 2>/dev/null |
      jq -r --arg tip "$tip" '[.[] | select(.headSha == $tip)][0].databaseId // ""')
    [ -z "$run" ] || break
  done
  [ -n "$run" ] || die 'GitHub does not list the run after a minute'
  sed -i.old '/^run /d' "$train" && rm -f "$train.old"
  echo "run $run" >>"$train"
  echo "run $run: linux, macos=$mac, windows=$windows; https://github.com/$repo/actions/runs/$run"
}

run_id() { awk '$1 == "run" { print $2 }' "$train" 2>/dev/null; }

# Ends at the first failed job rather than at the last job; 100 minutes at most.
wait_for() {
  local run jobs failed try=0
  run=$(run_id)
  [ -n "$run" ] || die 'no run was started'
  while [ $((try += 1)) -le 100 ]; do
    if jobs=$(gh run view "$run" --repo "$repo" --json status,conclusion,jobs 2>/dev/null); then
      failed=$(jq -r '.jobs[] | select(.conclusion == "failure") | "\(.databaseId) \(.name)"' <<<"$jobs")
      [ -z "$failed" ] || break
      if [ "$(jq -r .status <<<"$jobs")" = completed ]; then
        echo "run $run: $(jq -r .conclusion <<<"$jobs")"
        [ "$(jq -r .conclusion <<<"$jobs")" = success ] && return 0 || return 1
      fi
    fi
    sleep 60
  done
  [ -n "${failed:-}" ] || die "run $run has not ended in 100 minutes"
  local id name
  while read -r id name; do
    echo "failed: $name"
    # A log holds colours, which gh withholds unless it is told that they are wanted.
    { gh api --allow-escape-sequences "repos/$repo/actions/jobs/$id/logs" 2>/dev/null ||
      echo "error: no log; see https://github.com/$repo/actions/runs/$run"; } |
      sed -E $'s/^[^ ]+Z //; s/\x1b\\[[0-9;]*m//g' |
      grep -E -A 6 '^error|^ +FAIL |panicked at|^##\[error\]' | cut -c 1-240 | head -n 60 || true
  done <<<"$failed"
  return 1
}

# Takes the tool's line out of a description and leaves the author's words as they are.
clean_description() {
  local body cleaned
  body=$(gh pr view "$1" --repo "$repo" --json body --jq .body 2>/dev/null)
  cleaned=$(grep -viE "$credit" <<<"$body" || true)
  [ "$body" != "$cleaned" ] || return 0
  gh pr edit "$1" --repo "$repo" --body-file - <<<"$cleaned" >/dev/null 2>&1 ||
    die "#$1: its description could not be cleaned"
}

same_tree() { [ "$(git rev-parse "$1^{tree}")" = "$(git rev-parse "$2^{tree}")" ]; }

squash() {
  local n=$1 head=$2 body try error=''
  body=$(mktemp)
  tail -n +3 "$notes/$n.md" >"$body"
  people "$(head_ref "$n")" | awk 'NR == 1 { print "" } { print }' >>"$body"
  # GitHub works out anew whether it can merge after each merge before it.
  for try in 1 2 3 4 5 6; do
    if error=$(gh pr merge "$n" --repo "$repo" --squash --match-head-commit "$head" \
      --subject "$(head -n 1 "$notes/$n.md") (#$n)" --body-file "$body" 2>&1); then
      rm -f "$body"
      return 0
    fi
    sleep 5
  done
  die "#$n was not merged: $(grep -v '^hint\|^  ' <<<"$error" | tail -n 2)"
}

land() {
  [ -s "$train" ] || die 'no train is built'
  local run tip before kind n head step why try
  run=$(run_id)
  [ -n "$run" ] || die 'no run was started'
  tip=$(git rev-parse refs/train/tip)
  [ "$(gh run view "$run" --repo "$repo" --json headSha,conclusion --jq '.headSha + " " + .conclusion' 2>/dev/null)" = "$tip success" ] ||
    die "run $run did not pass on this train"
  before=$(awk '$1 == "base" { print $2 }' "$train")
  while read -r kind n head step <&3; do
    [ "$kind" = pr ] || continue
    fetch "$n"
    if [ "$(gh pr view "$n" --repo "$repo" --json state --jq .state 2>/dev/null)" = MERGED ]; then
      before=$step
      continue
    fi
    same_tree origin/main "$before" || die "main moved before #$n; build the train again"
    [ "$(git rev-parse "$(head_ref "$n")")" = "$head" ] || die "#$n has new commits; review them"
    why=$(blocked "$n")
    [ -z "$why" ] || die "#$n: $why"
    check_message "$n"
    clean_description "$n"
    squash "$n" "$head"
    for try in 1 2 3 4 5 6; do
      fetch
      ! same_tree origin/main "$step" || break
      sleep 3
    done
    same_tree origin/main "$step" || die "main after #$n is not what CI checked; look before going on"
    echo "merged #$n as $(git rev-parse --short origin/main)"
    before=$step
  done 3<"$train"
  tidy
}

# A worktree goes only when all it holds is what was merged.
tidy() {
  local kind n head step tree
  while read -r kind n head step <&3; do
    [ "$kind" = pr ] || continue
    tree=$root/.claude/worktrees/pr-$n
    if [ -e "$tree/.git" ]; then
      if [ "$(git -C "$tree" rev-parse HEAD)" = "$head" ] && [ -z "$(git -C "$tree" status --porcelain)" ]; then
        git worktree remove "$tree" && git branch --quiet -D "pr-$n" 2>/dev/null || true
      else
        echo "kept $tree: it holds work that was not merged"
      fi
    fi
    git update-ref -d "$(head_ref "$n")"
    rm -f "$notes/$n.reviewed" "$notes/$n.md"
  done 3<"$train"
  git push --quiet origin --delete "$branch" || echo "left $branch on GitHub"
  git update-ref -d refs/train/tip
  rm -f "$train"
}

command=${1:-}
[ $# -eq 0 ] || shift
case $command in
state | reviewed | build | check | land) "$command" "$@" ;;
wait) wait_for ;;
*) die 'usage: train.sh state <n>... | reviewed <n>... | build <n>... | check | wait | land' ;;
esac

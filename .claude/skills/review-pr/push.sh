#!/usr/bin/env bash
# Pushes the commits made in a pull request's worktree to that pull request's own branch, and
# nowhere else: never forced, never to the base, never over a push it has not seen.
# Usage: push.sh <pull request number>
set -euo pipefail

number=${1:?usage: push.sh <pull request number>}
[[ $number =~ ^[0-9]+$ ]] || { echo "not a pull request number: $number" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../../.." && pwd)
tree=$root/.claude/worktrees/pr-$number

refuse() {
  echo "not pushed: $1" >&2
  exit 1
}

[ -e "$tree/.git" ] || refuse "no worktree at $tree"
[ -z "$(git -C "$tree" status --porcelain)" ] || refuse 'the worktree has uncommitted changes'

pull=$(cd "$root" && gh pr view "$number" --json \
  state,isCrossRepository,maintainerCanModify,headRefName,baseRefName,headRepository,headRepositoryOwner)
field() { jq -r "$1" <<<"$pull"; }

[ "$(field .state)" = OPEN ] || refuse 'the pull request is not open'
[ "$(field '.isCrossRepository and (.maintainerCanModify | not)')" = false ] ||
  refuse 'the author does not let maintainers push to their fork'

branch=$(field .headRefName)
if [ "$(field .isCrossRepository)" = false ]; then
  case $branch in
  main | "$(field .baseRefName)" | release-please--*) refuse "$branch is not a pull request's to change" ;;
  esac
fi

remote=git@github.com:$(field .headRepositoryOwner.login)/$(field .headRepository.name).git
git -C "$tree" fetch --quiet "$remote" "refs/heads/$branch"
theirs=$(git -C "$tree" rev-parse FETCH_HEAD)
git -C "$tree" merge-base --is-ancestor "$theirs" HEAD ||
  refuse 'the branch has commits this worktree lacks; merge them first'
[ "$theirs" != "$(git -C "$tree" rev-parse HEAD)" ] || refuse 'there is nothing new'

git -C "$tree" log --oneline "$theirs..HEAD"
git -C "$tree" push "$remote" "HEAD:refs/heads/$branch"

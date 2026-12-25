#!/usr/bin/env bash
# Denies every command that changes a release, or speaks or merges on GitHub: only the maintainer
# does, from their own shell. The skills write a file and hand them the command.
# A push is put to the maintainer each time; so are, by settings.json, review-pr/push.sh and the
# steps of merge-prs/train.sh that push and merge.
# Reading always passes: each command of a line is judged alone, by its own flags.
set -euo pipefail

command=$(jq -r '.tool_input.command // ""')

# Without python the whole line is judged as one command, which only denies more.
commands=$(printf '%s' "$command" | python3 -I "$(dirname "$0")/split-commands.py" 2>/dev/null) ||
  commands=$(printf '%s' "$command" | tr '\n' ' ')
# A search or a page of a file may name any command.
commands=$(printf '%s\n' "$commands" |
  grep -vE '^ *(grep|rg|cat|head|tail|git( +-C +[^ ]+)* +(grep|log|show|diff))( |$)' || true)

decide() {
  jq -n --arg decision "$1" --arg reason "$2" '{
    hookSpecificOutput: {
      hookEventName: "PreToolUse",
      permissionDecision: $decision,
      permissionDecisionReason: $reason
    }
  }'
  exit 0
}
deny() { decide deny "$1"; }

has() { grep -qE "$1" <<<"$2"; }

if has 'gh +release +(create|edit|upload|delete)' "$commands"; then
  deny 'Releases are the maintainer'"'"'s alone. Write the change to a file and give the user the command to run it themselves.'
fi

# Closing and reopening are here because both can post a comment.
if has 'gh +(issue|pr|discussion)( +(-R|--repo)[ =]*[^ ]+)* +(comment|review|merge|close|reopen)\b' "$commands"; then
  deny 'Comments, reviews, merges and closing are the maintainer'"'"'s alone. Write the text to a file and give the user the command to run it themselves.'
fi

# `gh api` turns into a POST on its own once it is given a field or an input, unless told to GET.
# GraphQL is always a POST, so there the query itself says whether it reads.
writes() {
  local q="[\"']?"
  if has "gh +api( .*)? $q/?graphql$q( |\$)" "$1"; then
    has "query=$q *(query|fragment|\{)" "$1" || return 0
    has "query=$q@|--input|\bmutation\b *[A-Za-z0-9_]* *[({@]" "$1"
    return
  fi
  has "(-X|--method)[ =]*$q(POST|PATCH|PUT|DELETE)" "$1" && return 0
  has "(-X|--method)[ =]*$q(GET|HEAD)\b" "$1" && return 1
  has "(^| )$q(-f|-F|--field|--raw-field|--input)" "$1"
}
while IFS= read -r one; do
  if has 'gh +api\b' "$one" && writes "$one"; then
    deny 'This `gh api` call writes, or cannot be seen to only read. A read passes with `--method GET`, or in GraphQL with the query itself on the command line, not in a file or a variable. A write is the maintainer'"'"'s alone: put it in a file and give the user the command to run it themselves.'
  fi
done <<<"$commands"

# A cloud session has no shell of the maintainer's to push from, so it pushes its own branch.
if [ -z "${CLAUDE_CODE_REMOTE:-}" ] && has 'git( +-[Cc] +[^ ]+)* +push\b' "$commands"; then
  decide ask 'This command pushes. Allow it?'
fi

exit 0

#!/usr/bin/env bash
# Denies every command that changes a release, or speaks or merges on GitHub: only the maintainer
# does, from their own shell. The skills write a file and hand them the command.
# A push is put to the maintainer each time; so are, by settings.json, review-pr/push.sh and the
# steps of merge-prs/train.sh that push and merge.
set -euo pipefail

command=$(jq -r '.tool_input.command // ""')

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

reason='Releases are the maintainer'"'"'s alone. Write the change to a file and give the user the command to run it themselves.'

if printf '%s' "$command" | grep -qE 'gh +release +(create|edit|upload|delete)'; then
  deny "$reason"
fi

# Closing and reopening are here because both can post a comment.
if printf '%s' "$command" |
  grep -qE 'gh +(issue|pr|discussion)( +(-R|--repo)[ =]*[^ ]+)* +(comment|review|merge|close|reopen)\b'; then
  deny 'Comments, reviews, merges and closing are the maintainer'"'"'s alone. Write the text to a file and give the user the command to run it themselves.'
fi

# `gh api` turns into a POST on its own once it is given a field or an input.
if printf '%s' "$command" | grep -qE 'gh +api\b' &&
  printf '%s' "$command" | grep -qE '(-X|--method)[ =]*(POST|PATCH|PUT|DELETE)|(^| )(-f|-F|--field|--raw-field|--input)\b'; then
  deny "$reason"
fi

# A cloud session has no shell of the maintainer's to push from, so it pushes its own branch.
if [ -z "${CLAUDE_CODE_REMOTE:-}" ] && printf '%s' "$command" | grep -qE 'git( +-[Cc] +[^ ]+)* +push\b'; then
  decide ask 'This command pushes. Allow it?'
fi

exit 0

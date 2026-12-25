#!/usr/bin/env bash
# Denies every command that changes a release, pushes, or speaks or merges on GitHub: only the
# maintainer publishes, from their own shell. The skills write a file and hand them the command.
# The one way through is review-pr/push.sh, to a pull request's own branch, asked for each time.
set -euo pipefail

command=$(jq -r '.tool_input.command // ""')

deny() {
  jq -n --arg reason "$1" '{
    hookSpecificOutput: {
      hookEventName: "PreToolUse",
      permissionDecision: "deny",
      permissionDecisionReason: $reason
    }
  }'
  exit 0
}

reason='Releases and pushes are the maintainer'"'"'s alone. Write the change to a file and give the user the command to run it themselves.'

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
if [ -z "${CLAUDE_CODE_REMOTE:-}" ] && printf '%s' "$command" | grep -qE 'git +push\b'; then
  deny "$reason"
fi

exit 0

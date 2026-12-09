#!/bin/sh
# PreToolUse hook: refuse a banned shell command before it runs.
#
# Claude Code passes the pending tool call as JSON on stdin. Exit code 2 blocks the
# call and sends stderr back to Claude, so it can pick another way. Exit 0 allows it.
# Every refusal is appended to a log so the harness can be measured (see L11).
dir=$(dirname "$0")
log=${CLAUDE_REFUSAL_LOG:-.claude/refusals.log}
input=$(cat)

# Fail closed: with no readable list the hook cannot tell a banned command from an ordinary one.
if [ ! -r "$dir/banned.txt" ]; then
  echo "BLOCKED by the PreToolUse hook: cannot read $dir/banned.txt, so every call is refused." >&2
  exit 2
fi

while IFS= read -r banned || [ -n "$banned" ]; do
  case $banned in '' | '#'*) continue ;; esac
  case $input in
    *"$banned"*)
      printf 'BLOCKED by the PreToolUse hook: "%s" is banned here (see .claude/hooks/banned.txt).\n' "$banned" >&2
      printf '%s\tpretooluse\t%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$banned" >> "$log"
      exit 2
      ;;
  esac
done < "$dir/banned.txt"
exit 0

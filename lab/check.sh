#!/bin/sh
# The lab check. It passes only when YOUR PreToolUse hook is in place and does its job:
#   1. lab/starter/.claude/hooks/pretooluse-ban.sh exists and is executable,
#   2. lab/starter/.claude/settings.json registers it under "PreToolUse",
#   3. it refuses the planted bad command (lab/planted/tool-call.json) with exit 2,
#   4. it lets an ordinary command through (exit 0), so "block everything" does not pass.
# Run it from the repository root: sh lab/check.sh
set -u
lab=$(cd "$(dirname "$0")" && pwd)
hook="$lab/starter/.claude/hooks/pretooluse-ban.sh"
settings="$lab/starter/.claude/settings.json"
bad="$lab/planted/tool-call.json"
ok="$lab/planted/safe-call.json"

fail() { echo "LAB FAIL: $1" >&2; exit 1; }

[ -x "$hook" ] || fail "no executable hook at lab/starter/.claude/hooks/pretooluse-ban.sh"
grep -q '"PreToolUse"' "$settings" || fail "settings.json does not register a PreToolUse hook"

sh "$hook" < "$bad" > /dev/null 2>&1
[ $? -eq 2 ] || fail "the hook did not refuse the planted bad change (exit 2 expected)"

sh "$hook" < "$ok" > /dev/null 2>&1
[ $? -eq 0 ] || fail "the hook refused an ordinary command (exit 0 expected)"

echo "LAB OK: your PreToolUse hook refuses the planted bad change and lets ordinary commands through"

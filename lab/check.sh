#!/bin/sh
# The lab check. It passes only when YOUR PreToolUse hook is in place and does its job:
#   1. lab/starter/.claude/hooks/pretooluse-ban.sh exists and is executable,
#   2. lab/starter/.claude/settings.json registers THAT script as a PreToolUse hook
#      whose matcher covers Bash (read with jq, not a text search),
#   3. it refuses the planted bad command (lab/planted/tool-call.json) with exit 2,
#   4. it lets an ordinary command through (exit 0), so "block everything" does not pass,
#   5. it reads banned.txt: given a list holding only a fresh fragment, it refuses that
#      fragment and lets the force-push through, so a hard-coded answer does not pass.
# Every hook run happens in a scratch directory, so nothing lands in your real
# .claude/refusals.log. Run it from the repository root: sh lab/check.sh
# LAB_STARTER points the check at another starter directory (the repo's own tests use it).
set -u
lab=$(cd "$(dirname "$0")" && pwd)
starter=${LAB_STARTER:-$lab/starter}
hook="$starter/.claude/hooks/pretooluse-ban.sh"
settings="$starter/.claude/settings.json"
bad="$lab/planted/tool-call.json"
ok="$lab/planted/safe-call.json"

fail() { echo "LAB FAIL: $1" >&2; exit 1; }

command -v jq > /dev/null 2>&1 || fail "jq is required to read settings.json (install jq)"

[ -x "$hook" ] || fail "no executable hook at .claude/hooks/pretooluse-ban.sh"

jq -e '
  [ .hooks.PreToolUse[]?
    | select((.matcher // "") | test("^(\\*|)$|(^|\\|)Bash($|\\|)"))
    | .hooks[]?
    | select(.type == "command" and ((.command // "") | test("pretooluse-ban\\.sh\"?$"))) ]
  | length > 0' "$settings" > /dev/null 2>&1 \
  || fail "settings.json does not register .claude/hooks/pretooluse-ban.sh as a PreToolUse command hook for Bash"

scratch=$(mktemp -d) || fail "cannot make a scratch directory"
trap 'rm -rf "${scratch:?}"' EXIT

# run <hook> <input file>: run the hook from the scratch directory, print its exit code.
run() { (cd "$scratch" && sh "$1" < "$2" > /dev/null 2>&1); echo $?; }

[ "$(run "$hook" "$bad")" -eq 2 ] || fail "the hook did not refuse the planted bad change (exit 2 expected)"
[ "$(run "$hook" "$ok")" -eq 0 ] || fail "the hook refused an ordinary command (exit 0 expected)"

# Fresh list: a copy of the hook next to a banned.txt that holds only a new fragment.
mkdir "$scratch/probe"
cp "$hook" "$scratch/probe/pretooluse-ban.sh"
printf '# probe list\nlab-canary-fragment\n' > "$scratch/probe/banned.txt"
printf '{"tool_name":"Bash","tool_input":{"command":"echo lab-canary-fragment"}}\n' > "$scratch/canary.json"
[ "$(run "$scratch/probe/pretooluse-ban.sh" "$scratch/canary.json")" -eq 2 ] \
  || fail "the hook does not read banned.txt: it let through a fragment that banned.txt lists"
[ "$(run "$scratch/probe/pretooluse-ban.sh" "$bad")" -eq 0 ] \
  || fail "the hook refuses the force-push even when banned.txt does not list it (hard-coded answer)"

echo "LAB OK: your PreToolUse hook is registered for Bash, reads banned.txt, refuses the planted bad change and lets ordinary commands through"

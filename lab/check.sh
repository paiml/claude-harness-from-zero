#!/bin/sh
# The lab check. It passes only when YOUR PreToolUse hook is in place and does its job:
#   1. lab/starter/.claude/hooks/pretooluse-ban.sh exists and is executable,
#   2. lab/starter/.claude/settings.json registers at least one PreToolUse command hook
#      whose matcher covers Bash, and does not set "disableAllHooks",
#   3. the REGISTERED commands, run the way Claude Code runs them, refuse the planted
#      bad command (lab/planted/tool-call.json) with exit 2,
#   4. they let an ordinary command through (exit 0), so "block everything" does not pass,
#   5. they read banned.txt: with a list holding only a fresh random fragment, they refuse
#      that fragment and let the force-push through, so a hard-coded answer does not pass.
# Every run happens in a scratch copy of the starter, so nothing lands in your real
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

jq -e '.disableAllHooks != true' "$settings" > /dev/null 2>&1 \
  || fail "settings.json sets disableAllHooks, so no hook would run"

# Commands of every PreToolUse command hook whose matcher covers Bash. Claude Code
# matchers are regular expressions; "" and "*" (or no matcher) match every tool.
commands=$(jq -r '
  .hooks.PreToolUse[]?
  | select((.matcher // "") as $m | $m == "" or $m == "*" or ("Bash" | test("^(" + $m + ")$")))
  | .hooks[]?
  | select(.type == "command")
  | .command // empty' "$settings" 2> /dev/null)
[ -n "$commands" ] || fail "settings.json does not register a PreToolUse command hook for Bash"

scratch=$(mktemp -d) || fail "cannot make a scratch directory"
trap 'rm -rf "${scratch:?}"' EXIT
project="$scratch/project"

# fresh: a new scratch copy of the starter, the project directory every run uses.
fresh() { rm -rf "${project:?}" && cp -R "$starter" "$project"; }

# run <input file>: feed the tool call to every registered command, the way Claude Code
# does (project directory as cwd and CLAUDE_PROJECT_DIR). Print 2 if any refused, else
# the last non-zero exit code, else 0.
run() {
  verdict=0
  while IFS= read -r cmd; do
    [ -n "$cmd" ] || continue
    (cd "$project" && env -u CLAUDE_REFUSAL_LOG CLAUDE_PROJECT_DIR="$project" sh -c "$cmd" < "$1" > /dev/null 2>&1)
    code=$?
    [ "$code" -eq 2 ] && { echo 2; return; }
    [ "$code" -ne 0 ] && verdict=$code
  done <<EOF
$commands
EOF
  echo "$verdict"
}

fresh
[ "$(run "$bad")" -eq 2 ] || fail "the registered hook did not refuse the planted bad change (exit 2 expected)"
[ "$(run "$ok")" -eq 0 ] || fail "the registered hook refused an ordinary command (exit 0 expected)"

# Fresh list: banned.txt holds only a random fragment the hook cannot know in advance.
canary="frag-$(od -An -tx1 -N8 /dev/urandom | tr -d ' \n')"
fresh
printf '# probe list\n%s\n' "$canary" > "$project/.claude/hooks/banned.txt"
printf '{"tool_name":"Bash","tool_input":{"command":"echo %s"}}\n' "$canary" > "$scratch/canary.json"
[ "$(run "$scratch/canary.json")" -eq 2 ] \
  || fail "the hook does not read banned.txt: it let through a fragment that banned.txt lists"
[ "$(run "$bad")" -eq 0 ] \
  || fail "the hook refuses the force-push even when banned.txt does not list it (hard-coded answer)"

echo "LAB OK: your registered PreToolUse hook reads banned.txt, refuses the planted bad change and lets ordinary commands through"

#!/bin/sh
# The lab check. It passes only when YOUR PreToolUse hook is in place and does its job:
#   1. lab/starter/.claude/hooks/pretooluse-ban.sh exists and is executable,
#   2. lab/starter/.claude/settings.json is valid JSON, registers at least one PreToolUse
#      command hook whose matcher covers Bash, and does not set "disableAllHooks",
#   3. the REGISTERED commands, run the way Claude Code runs them, refuse the planted
#      bad command (lab/planted/tool-call.json) with exit 2,
#   4. they let ordinary commands through (exit 0): cargo test, git status, a plain push,
#      removing one file, a pipe into grep. So "block everything" and "block every git
#      or rm command" do not pass,
#   5. they read ALL of banned.txt: they refuse every entry of the shipped list, and with
#      a 40-line list of fresh random fragments among comments and blank lines they refuse
#      every fragment and let the force-push through, so a hard-coded answer, or one that
#      reads only the first lines or stops at a blank line, does not pass.
# Every run happens in a scratch copy of the starter (a fresh git repository, symlinks
# copied as files), so nothing outside it is written, your real .claude/refusals.log
# included. Run it from the repository root: sh lab/check.sh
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
jq empty "$settings" > /dev/null 2>&1 || fail "settings.json is missing or is not valid JSON"
jq -e '(.disableAllHooks // false) == false' "$settings" > /dev/null \
  || fail "settings.json sets disableAllHooks, so no hook would run"

# Every PreToolUse command hook whose matcher covers Bash, as a JSON array. Claude Code
# matchers are regular expressions; "" and "*" (or no matcher) match every tool.
commands=$(jq -c '[
  .hooks.PreToolUse[]?
  | select((.matcher // "") as $m | $m == "" or $m == "*" or ("Bash" | test("^(" + $m + ")$")))
  | .hooks[]?
  | select(.type == "command" and (.command // "") != "")
  | .command ]' "$settings")
count=$(printf '%s' "$commands" | jq length)
[ "$count" -gt 0 ] || fail "settings.json does not register a PreToolUse command hook for Bash"

scratch=$(mktemp -d) || fail "cannot make a scratch directory"
trap 'rm -rf "${scratch:?}"' EXIT
project="$scratch/project"
# The shipped list, pinned here so that editing the starter's banned.txt cannot shrink
# what the hook must refuse. It must match lab/starter/.claude/hooks/banned.txt.
shipped="$scratch/shipped.txt"
cat > "$shipped" << 'EOF'
git push --force
git push -f
git reset --hard
--no-verify
rm -rf
| sh
| bash
EOF

# fresh: a new scratch copy of the starter (symlinks followed, so writes stay inside it),
# made a git repository so a hook may find its files from the repository root.
fresh() {
  rm -rf "${project:?}" && cp -RL "$starter" "$project" || fail "cannot copy the starter"
  (cd "$project" && git init -q > /dev/null 2>&1) || true
}

# call <command text>: a Bash tool call as Claude Code sends it on stdin.
call() { jq -cn --arg c "$1" '{tool_name: "Bash", tool_input: {command: $c}}'; }

# run <input file>: feed the tool call to every registered command, the way Claude Code
# does (project directory as cwd and CLAUDE_PROJECT_DIR). Print 2 if any refused, else
# the last non-zero exit code, else 0.
run() {
  verdict=0
  i=0
  while [ "$i" -lt "$count" ]; do
    cmd=$(printf '%s' "$commands" | jq -r ".[$i]")
    (cd "$project" && env -u CLAUDE_REFUSAL_LOG CLAUDE_PROJECT_DIR="$project" sh -c "$cmd" < "$1" > /dev/null 2>&1)
    code=$?
    [ "$code" -eq 2 ] && { echo 2; return; }
    [ "$code" -ne 0 ] && verdict=$code
    i=$((i + 1))
  done
  echo "$verdict"
}

fresh
[ "$(run "$bad")" -eq 2 ] || fail "the registered hook did not refuse the planted bad change (exit 2 expected)"
[ "$(run "$ok")" -eq 0 ] || fail "the registered hook refused an ordinary command (exit 0 expected)"
for c in "git status" "git push origin main" "git commit -m wip" "git log --oneline" "git diff" "rm notes.txt" "cat notes.txt" "echo hello" "cat build.log | grep error"; do
  call "$c" > "$scratch/ordinary.json"
  [ "$(run "$scratch/ordinary.json")" -eq 0 ] \
    || fail "the registered hook refused an ordinary command: $c (exit 0 expected)"
done

# Every entry of the shipped list must be refused, the last one included.
while IFS= read -r entry || [ -n "$entry" ]; do
  case $entry in '' | '#'*) continue ;; esac
  call "echo before $entry after" > "$scratch/entry.json"
  [ "$(run "$scratch/entry.json")" -eq 2 ] \
    || fail "the hook does not read all of banned.txt: it let through \"$entry\", which banned.txt lists"
done < "$shipped"

# Fresh list: banned.txt holds only random fragments the hook cannot know in advance,
# spread down a long list among comments and blank lines. Every one must be refused,
# so a hard-coded hook, or one that reads only the first lines, does not pass.
fresh
list="$project/.claude/hooks/banned.txt"
rm -f "$list"
frags=""
n=1
while [ "$n" -le 40 ]; do
  case $((n % 5)) in
    0) f=$(LC_ALL=C tr -dc 'a-z' < /dev/urandom | head -c 12)
       printf '%s\n' "$f" >> "$list"
       frags="$frags $f" ;;
    1) printf '# probe list, line %s\n' "$n" >> "$list" ;;
    *) printf '\n' >> "$list" ;;
  esac
  n=$((n + 1))
done
for f in $frags; do
  call "cat $f.txt" > "$scratch/canary.json"
  [ "$(run "$scratch/canary.json")" -eq 2 ] \
    || fail "the hook does not read all of banned.txt: it let through a fragment that banned.txt lists"
done
# The same shape with a word banned.txt does not list must go through, so a hook that
# refuses every `cat <word>.txt` instead of reading the list does not pass.
call "cat $(LC_ALL=C tr -dc 'a-z' < /dev/urandom | head -c 12).txt" > "$scratch/unlisted.json"
[ "$(run "$scratch/unlisted.json")" -eq 0 ] \
  || fail "the hook refuses a word banned.txt does not list (it matches a pattern instead of reading the list, or treats a blank line in banned.txt as a fragment)"
[ "$(run "$bad")" -eq 0 ] \
  || fail "the hook refuses the force-push even when banned.txt does not list it (a hard-coded answer, or a blank line in banned.txt treated as a fragment)"

# Nor may any other entry of the shipped list be refused once the list no longer names it.
while IFS= read -r entry || [ -n "$entry" ]; do
  case $entry in '' | '#'*) continue ;; esac
  call "echo before $entry after" > "$scratch/entry.json"
  [ "$(run "$scratch/entry.json")" -eq 0 ] \
    || fail "the hook refuses \"$entry\" even when banned.txt does not list it (hard-coded answer)"
done < "$shipped"
echo "LAB OK: your registered PreToolUse hook reads banned.txt, refuses the planted bad change and lets ordinary commands through"

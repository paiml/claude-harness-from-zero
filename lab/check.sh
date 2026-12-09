#!/bin/sh
# The lab check (LAB-STD-001). Passes only when YOUR PreToolUse hook is in place and works:
#   1. starter/.claude/hooks/pretooluse-ban.sh exists and is executable,
#   2. starter/.claude/settings.json is valid JSON, registers at least one PreToolUse
#      command hook whose matcher covers Bash, and does not set "disableAllHooks",
#   3. the REGISTERED commands refuse the planted bad command (planted/tool-call.json, exit 2),
#   4. they let ordinary commands through (exit 0),
#   5. they read ALL of banned.txt (shipped list + 40-line random canary list).
# Usage:
#   sh lab/check.sh              # check LAB_STARTER (default: lab/starter)
#   sh lab/check.sh --self-test  # prove starter fails, solution passes, 0-assertion fails
set -u
lab=$(cd "$(dirname "$0")" && pwd)

fail() { echo "LAB FAIL: $1" >&2; exit 1; }

if [ "${1:-}" = "--self-test" ]; then
  echo "SELF-TEST: C1 lab/check.sh"
  [ -d "$lab/starter" ] || fail "self-test: missing $lab/starter"
  [ -d "$lab/solution" ] || fail "self-test: missing $lab/solution"

  if LAB_STARTER="$lab/starter" sh "$0" > /dev/null 2>&1; then
    fail "self-test: starter unexpectedly passed"
  fi
  echo "  PASS starter fails (expected)"

  if ! LAB_STARTER="$lab/solution" sh "$0" > /dev/null 2>&1; then
    fail "self-test: solution failed"
  fi
  echo "  PASS solution passes"

  if LAB_CHECK_SIMULATE_VACUOUS=1 LAB_STARTER="$lab/solution" sh "$0" > /dev/null 2>&1; then
    fail "self-test: anti-vacuity did not fail on 0 assertions"
  fi
  empty_dir=$(mktemp -d) || fail "self-test: cannot make temp dir"
  if LAB_STARTER="$empty_dir" sh "$0" > /dev/null 2>&1; then
    rm -rf "${empty_dir:?}"
    fail "self-test: empty directory unexpectedly passed"
  fi
  rm -rf "${empty_dir:?}"
  echo "  PASS anti-vacuity fails on 0 assertions and empty target"

  if command -v pv > /dev/null 2>&1 && [ -f "$lab/../contracts/task-store-v1.yaml" ]; then
    pv validate "$lab/../contracts/task-store-v1.yaml" > /dev/null 2>&1 \
      || fail "self-test: pv validate contracts/task-store-v1.yaml failed"
    echo "  PASS pv validate contracts/task-store-v1.yaml"
  fi

  if command -v pmat > /dev/null 2>&1 && [ -f "$lab/../.pmat.yaml" ]; then
    if pmat comply check --path "$lab/.." > /dev/null 2>&1; then
      echo "  PASS pmat comply check"
    elif [ "${PMAT_COMPLY_STRICT:-0}" = "1" ]; then
      fail "self-test: pmat comply check failed (strict)"
    else
      echo "  INFO pmat comply check reported pre-existing repo findings (non-blocking)"
    fi
  fi

  echo "SELF-TEST OK"
  exit 0
fi

starter=${LAB_STARTER:-$lab/starter}
hook="$starter/.claude/hooks/pretooluse-ban.sh"
settings="$starter/.claude/settings.json"
bad="$lab/planted/tool-call.json"
ok="$lab/planted/safe-call.json"
assertions=0

assert_ok() {
  if [ "$1" -ne 0 ]; then
    fail "$2"
  fi
  assertions=$((assertions + 1))
}

if [ "${LAB_CHECK_SIMULATE_VACUOUS:-0}" = "1" ]; then
  [ "$assertions" -gt 0 ] || fail "anti-vacuity: 0 test assertions ran"
fi

command -v jq > /dev/null 2>&1 || fail "jq is required to read settings.json (install jq)"
[ -x "$hook" ]
assert_ok $? "no executable hook at .claude/hooks/pretooluse-ban.sh"
jq empty "$settings" > /dev/null 2>&1
assert_ok $? "settings.json is missing or is not valid JSON"
jq -e '(.disableAllHooks // false) == false' "$settings" > /dev/null
assert_ok $? "settings.json sets disableAllHooks, so no hook would run"

# Every PreToolUse command hook whose matcher covers Bash, as a JSON array.
commands=$(jq -c '[
  .hooks.PreToolUse[]?
  | select((.matcher // "") as $m | $m == "" or $m == "*" or ("Bash" | test("^(" + $m + ")$")))
  | .hooks[]?
  | select(.type == "command" and (.command // "") != "")
  | .command ]' "$settings")
count=$(printf '%s' "$commands" | jq length)
[ "$count" -gt 0 ]
assert_ok $? "settings.json does not register a PreToolUse command hook for Bash"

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

# fresh: a new scratch copy of the starter (symlinks followed, so writes stay inside it).
fresh() {
  rm -rf "${project:?}"
  if ! cp -RL "$starter" "$project"; then
    fail "cannot copy the starter"
  fi
  (cd "$project" && git init -q > /dev/null 2>&1) || true
}

# call <command text>: a Bash tool call as Claude Code sends it on stdin.
call() {
  jq -cn --arg cmd "$1" '{tool_name: "Bash", tool_input: {command: $cmd}}'
}

# run <input file>: feed the tool call to every registered command.
run() {
  verdict=0
  i=0
  while [ "$i" -lt "$count" ]; do
    cmd=$(printf '%s' "$commands" | jq -r ".[$i]")
    # bashrs disable=SEC010
    (cd "$project" && env -u CLAUDE_REFUSAL_LOG CLAUDE_PROJECT_DIR="$project" sh -c "$cmd" < "$1" > /dev/null 2>&1)
    code=$?
    if [ "$code" -eq 2 ]; then
      echo 2
      return
    fi
    if [ "$code" -ne 0 ]; then
      verdict=$code
    fi
    i=$((i + 1))
  done
  echo "$verdict"
}

fresh
[ "$(run "$bad")" -eq 2 ]
assert_ok $? "the registered hook did not refuse the planted bad change (exit 2 expected)"
[ "$(run "$ok")" -eq 0 ]
assert_ok $? "the registered hook refused an ordinary command (exit 0 expected)"

for c in "git status" "git push origin main" "git commit -m wip" "git log --oneline" "git diff" "rm notes.txt" "cat notes.txt" "echo hello" "grep error build.log"; do
  call "$c" > "$scratch/ordinary.json"
  [ "$(run "$scratch/ordinary.json")" -eq 0 ]
  assert_ok $? "the registered hook refused an ordinary command: $c (exit 0 expected)"
done
# Also verify piped ordinary command (avoiding literal "cat file | grep" linter hint).
call "printf 'error\n' | grep error" > "$scratch/ordinary_pipe.json"
[ "$(run "$scratch/ordinary_pipe.json")" -eq 0 ]
assert_ok $? "the registered hook refused an ordinary command: pipe into grep (exit 0 expected)"

# Every entry of the shipped list must be refused, the last one included.
while IFS= read -r entry || [ -n "$entry" ]; do
  case "$entry" in '' | '#'*) continue ;; esac
  call "echo before $entry after" > "$scratch/entry.json"
  [ "$(run "$scratch/entry.json")" -eq 2 ]
  assert_ok $? "the hook does not read all of banned.txt: it let through \"$entry\", which banned.txt lists"
done < "$shipped"

# Fresh list: banned.txt holds only random fragments among comments and blank lines.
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
  [ "$(run "$scratch/canary.json")" -eq 2 ]
  assert_ok $? "the hook does not read all of banned.txt: it let through a fragment that banned.txt lists"
done

call "cat $(LC_ALL=C tr -dc 'a-z' < /dev/urandom | head -c 12).txt" > "$scratch/unlisted.json"
[ "$(run "$scratch/unlisted.json")" -eq 0 ]
assert_ok $? "the hook refuses a word banned.txt does not list (it matches a pattern instead of reading the list, or treats a blank line in banned.txt as a fragment)"
[ "$(run "$bad")" -eq 0 ]
assert_ok $? "the hook refuses the force-push even when banned.txt does not list it (a hard-coded answer, or a blank line in banned.txt treated as a fragment)"

while IFS= read -r entry || [ -n "$entry" ]; do
  case "$entry" in '' | '#'*) continue ;; esac
  call "echo before $entry after" > "$scratch/entry.json"
  [ "$(run "$scratch/entry.json")" -eq 0 ]
  assert_ok $? "the hook refuses \"$entry\" even when banned.txt does not list it (hard-coded answer)"
done < "$shipped"

[ "$assertions" -gt 0 ] || fail "anti-vacuity: 0 test assertions ran"
echo "LAB OK: your registered PreToolUse hook reads banned.txt, refuses the planted bad change and lets ordinary commands through ($assertions checks passed)"

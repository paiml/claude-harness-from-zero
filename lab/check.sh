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
#   sh lab/check.sh --self-test  # repo-checkout self-test (requires lab/solution/)
set -u
lab=$(cd "$(dirname "$0")" && pwd)
MIN_ASSERTIONS=35

fail() { echo "LAB FAIL: $1" >&2; exit 1; }

if [ "${1:-}" = "--self-test" ]; then
  echo "SELF-TEST: C1 lab/check.sh"
  [ -d "$lab/starter" ] || fail "self-test: missing $lab/starter"
  [ -d "$lab/solution" ] || fail "self-test: missing $lab/solution (run --self-test from a repo checkout)"

  st_scratch=$(mktemp -d) || fail "self-test: cannot make temp dir"
  trap 'rm -rf "${st_scratch:?}"' EXIT
  trap 'exit 130' INT
  trap 'exit 143' TERM

  # 1. Starter must fail because the PreToolUse hook is missing.
  LAB_STARTER="$lab/starter" sh "$0" > "$st_scratch/starter.log" 2>&1
  rc=$?
  [ "$rc" -ne 0 ] || fail "self-test: starter unexpectedly passed"
  case $(cat "$st_scratch/starter.log") in
    *"LAB FAIL:"*"no executable hook"*) ;;
    *) cat "$st_scratch/starter.log" >&2; fail "self-test: starter failed for unexpected reason" ;;
  esac
  echo "  PASS starter fails with expected missing-hook error"

  # 2. Reference solution must pass with LAB OK.
  LAB_STARTER="$lab/solution" sh "$0" > "$st_scratch/solution.log" 2>&1
  rc=$?
  if [ "$rc" -ne 0 ]; then
    cat "$st_scratch/solution.log" >&2
    fail "self-test: solution failed"
  fi
  case $(cat "$st_scratch/solution.log") in
    *"LAB OK:"*) ;;
    *) cat "$st_scratch/solution.log" >&2; fail "self-test: solution did not print LAB OK" ;;
  esac
  echo "  PASS solution passes"

  # 3. Allow-all hook must fail on the planted bad command.
  cp -RL "$lab/solution" "$st_scratch/allow-all" || fail "self-test: cannot copy solution"
  printf '#!/bin/sh\ncat > /dev/null\nexit 0\n' > "$st_scratch/allow-all/.claude/hooks/pretooluse-ban.sh"
  chmod +x "$st_scratch/allow-all/.claude/hooks/pretooluse-ban.sh"
  LAB_STARTER="$st_scratch/allow-all" sh "$0" > "$st_scratch/allow-all.log" 2>&1
  rc=$?
  [ "$rc" -ne 0 ] || fail "self-test: allow-all hook unexpectedly passed"
  case $(cat "$st_scratch/allow-all.log") in
    *"did not refuse the planted bad change"*) ;;
    *) cat "$st_scratch/allow-all.log" >&2; fail "self-test: allow-all hook failed for unexpected reason" ;;
  esac
  echo "  PASS allow-all hook fails on planted bad command"

  # 4. Block-all hook must fail on an ordinary command.
  cp -RL "$lab/solution" "$st_scratch/block-all" || fail "self-test: cannot copy solution"
  printf '#!/bin/sh\ncat > /dev/null\nexit 2\n' > "$st_scratch/block-all/.claude/hooks/pretooluse-ban.sh"
  chmod +x "$st_scratch/block-all/.claude/hooks/pretooluse-ban.sh"
  LAB_STARTER="$st_scratch/block-all" sh "$0" > "$st_scratch/block-all.log" 2>&1
  rc=$?
  [ "$rc" -ne 0 ] || fail "self-test: block-all hook unexpectedly passed"
  case $(cat "$st_scratch/block-all.log") in
    *"refused an ordinary command"*) ;;
    *) cat "$st_scratch/block-all.log" >&2; fail "self-test: block-all hook failed for unexpected reason" ;;
  esac
  echo "  PASS block-all hook fails on ordinary command"

  # 5. Empty directory must fail with missing hook.
  mkdir -p "$st_scratch/empty"
  LAB_STARTER="$st_scratch/empty" sh "$0" > "$st_scratch/empty.log" 2>&1
  rc=$?
  [ "$rc" -ne 0 ] || fail "self-test: empty directory unexpectedly passed"
  case $(cat "$st_scratch/empty.log") in
    *"LAB FAIL:"*"no executable hook"*) ;;
    *) cat "$st_scratch/empty.log" >&2; fail "self-test: empty target failed for unexpected reason" ;;
  esac
  echo "  PASS empty target fails with missing-hook error"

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
trap 'exit 130' INT
trap 'exit 143' TERM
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
  rm -rf "${project:?}" || fail "cannot clear the old copy"
  if ! cp -RL "$starter" "$project"; then
    fail "cannot copy the starter"
  fi
  (
    cd "$project" || exit 1
    git init -q > /dev/null 2>&1
  ) || true
}

# call <command text>: a Bash tool call as Claude Code sends it on stdin.
call() {
  jq -cn --arg cmd "$1" '{tool_name: "Bash", tool_input: {command: $cmd}}'
}

# run <input file>: feed the tool call to every registered command, the way Claude Code
# does (project directory as cwd and CLAUDE_PROJECT_DIR).
run() {
  verdict=0
  i=0
  while [ "$i" -lt "$count" ]; do
    cmd=$(printf '%s' "$commands" | jq -r ".[$i]")
    # The registered command is a shell string from settings.json, which Claude Code itself runs
    # through a shell; the check does the same, from a file so the linter sees a plain script path.
    cmd_script="$scratch/cmd.sh"
    printf '%s\n' "$cmd" > "$cmd_script"
    (
      cd "$project" || exit 1
      env -u CLAUDE_REFUSAL_LOG CLAUDE_PROJECT_DIR="$project" sh "$cmd_script" < "$1" > /dev/null 2>&1
    )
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

for c in "git status" "git push origin main" "git commit -m wip" "git log --oneline" "git diff" "rm notes.txt" "cat notes.txt" "echo hello" "cat build.log | grep error"; do
  call "$c" > "$scratch/ordinary.json"
  [ "$(run "$scratch/ordinary.json")" -eq 0 ]
  assert_ok $? "the registered hook refused an ordinary command: $c (exit 0 expected)"
done

# Every entry of the shipped list must be refused, the last one included.
shipped_count=0
while IFS= read -r entry || [ -n "$entry" ]; do
  case "$entry" in '' | '#'*) continue ;; esac
  shipped_count=$((shipped_count + 1))
  call "echo before $entry after" > "$scratch/entry.json"
  [ "$(run "$scratch/entry.json")" -eq 2 ]
  assert_ok $? "the hook does not read all of banned.txt: it let through \"$entry\", which banned.txt lists"
done < "$shipped"
[ "$shipped_count" -gt 0 ] || fail "anti-vacuity: shipped banned list is empty"

# Fresh list: banned.txt holds only random fragments among comments and blank lines.
fresh
list="$project/.claude/hooks/banned.txt"
rm -f "$list"
frags=""
canary_count=0
n=1
while [ "$n" -le 40 ]; do
  case $((n % 5)) in
    0) f=$(LC_ALL=C tr -dc 'a-z' < /dev/urandom | head -c 12)
       printf '%s\n' "$f" >> "$list"
       frags="$frags $f"
       canary_count=$((canary_count + 1)) ;;
    1) printf '# probe list, line %s\n' "$n" >> "$list" ;;
    *) printf '\n' >> "$list" ;;
  esac
  n=$((n + 1))
done
[ "$canary_count" -gt 0 ] || fail "anti-vacuity: generated canary list is empty"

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

[ "$assertions" -ge "$MIN_ASSERTIONS" ] || fail "anti-vacuity: expected at least $MIN_ASSERTIONS checks, ran $assertions"
echo "LAB OK: your registered PreToolUse hook reads banned.txt, refuses the planted bad change and lets ordinary commands through ($assertions checks passed)"

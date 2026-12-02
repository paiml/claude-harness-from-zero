#!/bin/sh
# The L11 measurement: how often the harness refused something, and how much work was redone.
#
#   sh scripts/measure.sh
#
# Reads the refusal log written by the hooks (.claude/refusals.log, one line per refusal:
# time, stage, detail) and the git history of the current repo. Prints one line per measure:
#   refusals   every hook refusal
#   pretooluse refusals by the PreToolUse hook (banned commands)
#   stop       refusals by the Stop hook (done while not green)
#   commits    commits on the current branch
#   reverts    commits whose subject starts with "Revert"
#   rework     commits whose subject starts with "fix" or "rework" (work done again)
set -eu
log=${REFUSAL_LOG:-.claude/refusals.log}

count_refusals() {
  [ -f "$log" ] || { echo 0; return; }
  awk -F '\t' -v stage="$1" '$2 == stage { n++ } END { print n + 0 }' "$log"
}

subjects=$(git log --format=%s)
commits=$(printf '%s\n' "$subjects" | grep -c . || true)
reverts=$(printf '%s\n' "$subjects" | grep -c '^Revert' || true)
rework=$(printf '%s\n' "$subjects" | grep -ciE '^(fix|rework)' || true)
pre=$(count_refusals pretooluse)
stop=$(count_refusals stop)

echo "refusals=$((pre + stop))"
echo "pretooluse=$pre"
echo "stop=$stop"
echo "commits=$commits"
echo "reverts=$reverts"
echo "rework=$rework"

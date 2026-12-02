#!/bin/sh
# Stop hook: Claude may not say "done" while the tests are red.
#
# Claude Code runs this when Claude tries to finish its turn. Exit code 2 refuses the stop
# and sends stderr back to Claude, which then has to keep working. Exit 0 lets it stop.
# STOP_TEST_CMD is the check command (default: cargo test, then the L08 receipt); tests override it.
log=${CLAUDE_REFUSAL_LOG:-.claude/refusals.log}
cmd=${STOP_TEST_CMD:-cargo test --quiet && sh scripts/receipt.sh}
cat > /dev/null

if sh -c "$cmd" > /dev/null 2>&1; then
  exit 0
fi
printf 'BLOCKED by the Stop hook: "%s" is not green. No receipt, not done: fix it before you say you are done.\n' "$cmd" >&2
printf '%s\tstop\t%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$cmd" >> "$log"
exit 2

#!/bin/sh
# The L07 gate: `pmat comply` must pass and line coverage must be exactly 100 percent.
#
#   scripts/coverage-gate.sh            run both steps
#   scripts/coverage-gate.sh comply     only pmat comply
#   scripts/coverage-gate.sh coverage   only the coverage check
#
# Coverage is measured the way pmat documents: LLVM coverage data, then
# `pmat query --coverage-gaps` to list what is missing. COVERAGE_JSON points at the
# coverage JSON (default target/coverage.json); COVERAGE_GENERATE=0 reuses an existing one.
set -eu
step=${1:-all}
json=${COVERAGE_JSON:-target/coverage.json}

comply() {
  pmat comply check
}

coverage() {
  if [ "${COVERAGE_GENERATE:-1}" = 1 ]; then
    # --no-report keeps the data of the last run. A line that only a removed test ran would still count as covered.
    cargo llvm-cov clean --workspace
    cargo llvm-cov test --no-report
    cargo llvm-cov report --json --output-path "$json"
  fi
  # llvm-cov export JSON ends with the totals: {"lines":{"count":N,"covered":M,...}}
  lines=$(grep -o '"lines":{"count":[0-9]*,"covered":[0-9]*' "$json" | tail -n 1)
  count=$(printf '%s' "$lines" | sed 's/.*"count":\([0-9]*\),.*/\1/')
  covered=$(printf '%s' "$lines" | sed 's/.*"covered":\([0-9]*\)$/\1/')
  if [ -z "$count" ] || [ "$count" -eq 0 ]; then
    echo "coverage gate: no line counts found in $json" >&2
    exit 1
  fi
  if [ "$count" -ne "$covered" ]; then
    echo "coverage gate: $covered of $count lines covered, 100 percent is required" >&2
    pmat query --coverage-gaps --coverage-file "$json" --limit 30 --exclude-tests >&2 || true
    exit 1
  fi
  echo "coverage gate: $covered of $count lines covered (100 percent)"
}

case $step in
  comply) comply ;;
  coverage) coverage ;;
  all) comply && coverage ;;
  *) echo "usage: coverage-gate.sh [comply|coverage|all]" >&2; exit 2 ;;
esac

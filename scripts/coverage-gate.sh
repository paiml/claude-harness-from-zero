#!/bin/sh
# The L07 gate: `pmat comply` must pass and line coverage must be exactly 100 percent.
#
#   scripts/coverage-gate.sh            run both steps
#   scripts/coverage-gate.sh comply     only pmat comply
#   scripts/coverage-gate.sh coverage   only the coverage check
#
# Coverage is read through pmat, never from raw llvm-cov output. cargo-llvm-cov only
# writes the LLVM coverage JSON that pmat consumes; this script then asks pmat for
# every function's line counts (`pmat query --coverage --coverage-file`) and for the
# gaps (`pmat query --coverage-gaps`). The gate counts functions, not whole-file lines:
# a line outside any function is not counted (see README, "Coverage gate").
#
# COVERAGE_JSON is the coverage JSON (default target/coverage.json);
# COVERAGE_GENERATE=0 reuses an existing one. PMAT overrides the pmat binary (tests use a fake).
# The llvm-cov target dir is kept inside the repo (.pmat/) because the shared cargo
# target dir holds profile data from other projects, which makes the merge fail.
set -eu
step=${1:-all}
json=${COVERAGE_JSON:-target/coverage.json}
pmat=${PMAT:-pmat}

comply() {
  "$pmat" comply check
}

coverage() {
  if [ "${COVERAGE_GENERATE:-1}" = 1 ]; then
    mkdir -p "$(dirname "$json")"
    export CARGO_LLVM_COV_TARGET_DIR=${CARGO_LLVM_COV_TARGET_DIR:-.pmat/llvm-cov}
    cargo llvm-cov test --no-report
    cargo llvm-cov report --json --output-path "$json"
  fi
  # pmat prints one object per function with line_coverage_pct, lines_covered,
  # lines_total, missed_lines and definition_type. Structs and enums carry no lines.
  report=$("$pmat" query --coverage --coverage-file "$json" --limit 100000 --exclude-tests --format json)
  summary=$(printf '%s\n' "$report" | awk -F': ' '
    /"definition_type"/ { isfn = ($2 ~ /"function"/) }
    /"lines_total"/     { if (isfn) { T += $2 + 0; funcs++; if ($2 + 0 == 0) nodata++ } }
    /"lines_covered"/   { if (isfn) C += $2 + 0 }
    /"missed_lines"/    { if (isfn && $2 + 0 > 0) missed++ }
    END { printf "%d %d %d %d %d\n", funcs + 0, T + 0, C + 0, missed + 0, nodata + 0 }')
  set -- $summary
  funcs=$1 count=$2 covered=$3 missed=$4 nodata=$5
  if [ "$funcs" -eq 0 ] || [ "$count" -eq 0 ]; then
    echo "coverage gate: no function line counts found in $json" >&2
    exit 1
  fi
  if [ "$nodata" -ne 0 ] || [ "$missed" -ne 0 ] || [ "$count" -ne "$covered" ]; then
    echo "coverage gate: $covered of $count lines covered, 100 percent is required" >&2
    "$pmat" query --coverage-gaps --coverage-file "$json" --limit 30 --exclude-tests >&2 || true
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

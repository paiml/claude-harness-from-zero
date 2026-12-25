#!/bin/sh
# The L08 receipt: "no receipt, not done".
#
# A change is only done when this script prints RECEIPT OK. It proves four things:
#   1. every contract validates (pv validate),
#   2. every falsification test named in a contract has a Rust test of that name,
#   3. those tests run and pass: a test that is switched off does not count,
#   4. each contract states planted faults, and as many are refused as it states.
set -eu
contracts=${CONTRACTS_DIR:-contracts}
tests=${CONTRACT_TESTS:-tests/contract.rs}

command -v pv > /dev/null || { echo "receipt: pv is not installed (provable-contracts verifier)" >&2; exit 1; }

for c in "$contracts"/*.yaml; do
  pv validate "$c" > /dev/null || { echo "receipt: $c does not validate" >&2; exit 1; }
  ids=$(sed -n 's/^- id: FALSIFY-\([A-Z0-9-]*\)$/\1/p' "$c" | tr 'A-Z-' 'a-z_')
  [ -n "$ids" ] || { echo "receipt: $c has no falsification tests" >&2; exit 1; }
  for id in $ids; do
    grep -q "fn falsify_${id}_" "$tests" || { echo "receipt: no test falsify_${id}_* for $c" >&2; exit 1; }
  done
done

cargo test --quiet --test contract > /dev/null || { echo "receipt: contract tests are red" >&2; exit 1; }

# Green is not enough: a test that is switched off is green too. So each named test is run alone. It must say "ok", and
# it must refuse as many planted faults as its entry in the contract states with "each of N planted faults".
for c in "$contracts"/*.yaml; do
  stated=0
  for id in $(sed -n 's/^- id: FALSIFY-\([A-Z0-9-]*\)$/\1/p' "$c"); do
    name=$(echo "$id" | tr 'A-Z-' 'a-z_')
    # Two threads, so that the name of the test and its result stand on one line of their own.
    said=$(cargo test --quiet --test contract "falsify_${name}_" -- --nocapture --format pretty --test-threads=2 --color never 2> /dev/null) || { echo "receipt: falsify_${name}_* of $c is red" >&2; exit 1; }
    { printf '%s\n' "$said" | grep -q "^test falsify_${name}_[a-z0-9_]* \.\.\. ok$" && ! printf '%s\n' "$said" | grep -q '\.\.\. ignored'; } || { echo "receipt: falsify_${name}_* of $c did not run" >&2; exit 1; }
    want=$(sed -n "/^- id: FALSIFY-$id\$/,/^- id: /s/.*each of \([1-9][0-9]*\) planted faults.*/\1/p" "$c")
    got=$(printf '%s\n' "$said" | grep -c '^fault refused: ') || true
    [ "$got" = "${want:-0}" ] || { echo "receipt: FALSIFY-$id of $c states ${want:-0} planted faults, $got were refused" >&2; exit 1; }
    stated=$((stated + ${want:-0}))
  done
  [ "$stated" -gt 0 ] || { echo "receipt: $c states no planted fault" >&2; exit 1; }
done
echo "RECEIPT OK: $(ls "$contracts"/*.yaml | wc -l | tr -d ' ') contract(s) valid, every falsification test present and green"

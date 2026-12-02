#!/bin/sh
# The L08 receipt: "no receipt, not done".
#
# A change is only done when this script prints RECEIPT OK. It proves three things:
#   1. every contract validates (pv validate),
#   2. every falsification test named in a contract has a Rust test of that name,
#   3. those tests pass.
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
echo "RECEIPT OK: $(ls "$contracts"/*.yaml | wc -l | tr -d ' ') contract(s) valid, every falsification test present and green"

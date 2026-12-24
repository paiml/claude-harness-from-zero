# Lesson 8: Provable Contracts and Receipts

Runs at tag `L08`. To type it yourself: `git checkout L08` in a fresh clone, then the lines after each `$`.

> Here is the contract in the terminal. It lists six falsification IDs. (`FALSIFY-TS-001`, `FALSIFY-TS-006`, `ids=6`)

```console
$ grep '^- id: FALSIFY' contracts/task-store-v1.yaml
- id: FALSIFY-TS-001
- id: FALSIFY-TS-002
- id: FALSIFY-TS-003
- id: FALSIFY-TS-004
- id: FALSIFY-TS-005
- id: FALSIFY-TS-006
$ echo "ids=$(grep -c '^- id: FALSIFY' contracts/task-store-v1.yaml)"
ids=6
```

> The test file has six tests with the same numbers. (`falsify_ts_001_ids_are_unique_and_increase`, `falsify_ts_006_save_then_load_round_trips`, `tests=6`)

```console
$ grep 'fn falsify_ts' tests/contract.rs
fn falsify_ts_001_ids_are_unique_and_increase() {
fn falsify_ts_002_blank_text_is_rejected() {
fn falsify_ts_003_unknown_id_is_rejected() {
fn falsify_ts_004_done_is_idempotent() {
fn falsify_ts_005_list_order_is_insertion_order() {
fn falsify_ts_006_save_then_load_round_trips() {
$ echo "tests=$(grep -c 'fn falsify_ts' tests/contract.rs)"
tests=6
```

> The receipt script opens with the three things it proves. (`1. every contract validates`, `2. every falsification test`, `3. those tests pass`)

```console
$ head -n 7 scripts/receipt.sh
#!/bin/sh
# The L08 receipt: "no receipt, not done".
#
# A change is only done when this script prints RECEIPT OK. It proves three things:
#   1. every contract validates (pv validate),
#   2. every falsification test named in a contract has a Rust test of that name,
#   3. those tests pass.
```

> Now a short loop looks up a test for every ID. Nothing is missing. Six of six match. (`found 001`, `found 002`, `found 003`, `found 004`, `found 005`, `found 006`)

```console
$ echo 'grep -q "^fn falsify_ts_$1_" tests/contract.rs && echo found $1 || echo no test falsify_ts_$1' > look.sh
$ for n in $(sed -n 's/^- id: FALSIFY-TS-//p' contracts/task-store-v1.yaml); do sh look.sh $n; done
found 001
found 002
found 003
found 004
found 005
found 006
```

> Then you ask for a test number seven. There is none, and the message gives you its name. A missing proof with a name is easy to fix. (`no test falsify_ts_007`)

```console
$ sh look.sh 007
no test falsify_ts_007
```

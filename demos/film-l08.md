# Lesson 8, the film: Provable Contracts and Receipts

Runs at tag `L08`. To type it yourself: `git checkout L08` in a fresh clone, then the lines after each `$`.

> Here is the contract in the terminal. It lists six falsification IDs. (`FALSIFY-TS-001`, `FALSIFY-TS-006`)

```console
$ grep '^- id: F' contracts/task-store-v1.yaml|cut -c7-
FALSIFY-TS-001
FALSIFY-TS-002
FALSIFY-TS-003
FALSIFY-TS-004
FALSIFY-TS-005
FALSIFY-TS-006
```

> The test file has six tests with the same numbers. (`falsify_ts_001_ids_are_unique_and_increase`, `falsify_ts_006_save_then_load_round_trips`)

```console
$ grep -o 'falsify_ts_0[^(]*' tests/contract.rs
falsify_ts_001_ids_are_unique_and_increase
falsify_ts_002_blank_text_is_rejected
falsify_ts_003_unknown_id_is_rejected
falsify_ts_004_done_is_idempotent
falsify_ts_005_list_order_is_insertion_order
falsify_ts_006_save_then_load_round_trips
```

> The receipt script opens with the three things it proves. (`1. every contract validates`, `2. every falsification test`, `3. those tests pass`)

```console
$ awk 'NR>4&&NR<8{print$2,$3,$4,$5,5<NF?"...":""}' scripts/receipt.sh
1. every contract validates ...
2. every falsification test ...
3. those tests pass. 
```

> Now a short loop looks up a test for every ID. Nothing is missing. Six of six match. (`ts_001`, `ts_006`)

```console
$ bash -c 'T=tests/contract.rs;for i in {1..6};do grep -o ts_00$i $T;done'
ts_001
ts_002
ts_003
ts_004
ts_005
ts_006
```

> Then you ask for a test number seven. There is none, and the message gives you its name. The receipt first asks for the tool pv. The film has the real one. Here an empty script stands in for it, so this step shows the missing test, and not that the contract is valid. (`no test falsify_ts_007_`)

```console
$ sed -i s/TS-006/TS-007/ contracts/*.yaml
$ mkdir bin; echo '#!/bin/sh' > bin/pv; chmod +x bin/pv
$ PATH=bin:$PATH sh scripts/receipt.sh
receipt: no test falsify_ts_007_* for contracts/task-store-v1.yaml
```

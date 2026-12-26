# Lesson 8, a card of the film: RECEIPT OK

Runs at tag `L08`. To type it yourself: `git checkout L08` in a fresh clone, then the lines after each `$`.

> The film shows these lines on a card, not in its terminal. The tool that checks this file knows only the tools of the system. So the file `tools.sh` adds Cargo. In your own terminal you do not need it. (`tools.sh`)

```console
$ echo 'HOME=$(getent passwd $(id -u) | cut -d: -f6); PATH=$HOME/.cargo/bin:$PATH' > tools.sh
$ ls tools.sh
tools.sh
```

> The receipt runs with the real tools: the contract is valid, each test is there, and all are green. (`RECEIPT OK`)

```console
$ . ./tools.sh; sh scripts/receipt.sh 2>&1 | tail -n 1
RECEIPT OK: 1 contract(s) valid, every falsification test present and green
```

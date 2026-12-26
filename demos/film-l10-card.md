# Lesson 10, a card of the film: Red Tests, No Receipt

Runs at tag `L10`. To type it yourself: `git checkout L10` in a fresh clone, then the lines after each `$`.

> The film shows these lines on a card, not in its terminal. The tool that checks this file knows only the tools of the system. So the file `tools.sh` adds Cargo. In your own terminal you do not need it. (`tools.sh`)

```console
$ echo 'HOME=$(getent passwd $(id -u) | cut -d: -f6); PATH=$HOME/.cargo/bin:$PATH' > tools.sh
$ ls tools.sh
tools.sh
```

> Someone switches off the check for an empty text. The tests of the contract find it, and there is no receipt. (`receipt: contract tests are red`)

```console
$ sed -i 's/text.is_empty()/false/' src/lib.rs
$ . ./tools.sh; sh scripts/receipt.sh 2>&1 | tail -n 1
receipt: contract tests are red
```

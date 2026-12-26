# Lesson 3, a card of the film: A Test Turns Red

Runs at tag `L03`. To type it yourself: `git checkout L03` in a fresh clone, then the lines after each `$`.

> The film shows these lines on a card, not in its terminal. The tool that checks this file knows only the tools of the system. So the file `tools.sh` adds Cargo. In your own terminal you do not need it. (`tools.sh`)

```console
$ echo 'HOME=$(getent passwd $(id -u) | cut -d: -f6); PATH=$HOME/.cargo/bin:$PATH' > tools.sh
$ ls tools.sh
tools.sh
```

> Someone takes the push rule out of the settings. The test with that name fails. (`test pushing_asks_first ... FAILED`)

```console
$ sed -i /push/d .claude/settings.json
$ . ./tools.sh; cargo test 2>&1 | grep '^test .*_.*FAILED'
test pushing_asks_first ... FAILED
```

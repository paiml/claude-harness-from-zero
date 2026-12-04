#!/bin/sh
# EXAMPLE ONLY (L11): builds a throwaway git repo whose history has the commit subjects
# the L11 narration names (a Revert, a fix, wip, stuff), then prints its subjects.
# Nothing here is part of the harness. The repo is created in the directory you pass.
#
#   sh scripts/example-history.sh /path/to/empty-dir
#   sh scripts/measure.sh   (run inside that directory afterwards)
set -eu
dir=${1:?usage: example-history.sh <empty-dir>}
mkdir -p "$dir"
cd "$dir"
git init -q
commit() {
  git -c user.name=example -c user.email=example@example.invalid \
    commit -q --allow-empty -m "$1"
}
commit "add store"
commit "fix store"
commit 'Revert "fix store"'
commit "wip"
commit "stuff"
git log --format=%s

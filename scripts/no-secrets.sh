#!/bin/sh
# Looks for keys in the files of this repo. Exit code 1 if one is found. It names the file, never the key.
#   sh scripts/no-secrets.sh [folder]
# It reads the files that git knows and the new ones that git does not ignore. It does not read the history.
set -eu
folder=${1:-.}
keys='gh[pousr]_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{60}|s[k]-(ant|proj|svcacct)-[A-Za-z0-9_-]{20}'
keys="$keys|(AKIA|ASIA)[0-9A-Z]{16}|AIza[A-Za-z0-9_-]{35}|xox[abprs]-[A-Za-z0-9-]{20}|[rs]k_live_[A-Za-z0-9]{20}"
keys="$keys|-----BEGIN [A-Z ]*PRIVATE KEY( BLOCK)?-----"
files=$(git -C "$folder" ls-files --cached --others --exclude-standard | wc -l) || files=0
[ "$files" -gt 0 ] || { echo "no-secrets: there is no file to read" >&2; exit 2; }
code=0
found=$(git -C "$folder" grep --no-color --untracked -lIE -e "$keys") || code=$?
case "$code" in
  0) printf '%s\n' "$found" | sed 's/^/a key stands in /' >&2; exit 1 ;;
  1) echo "no keys found in $((files)) files" ;;
  *) echo "no-secrets: git grep failed" >&2; exit 2 ;;
esac

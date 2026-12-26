#!/bin/sh
# Looks for keys in the files of this repo. Exit code 1 if one is found. It names the file, never the key.
#   sh scripts/no-secrets.sh [folder]
# It reads every file that git tracks, also one that .gitignore names, and the new ones that git does not ignore.
# Binary files and UTF-16 are read too. A packed file is not opened, and the history is not read.
# Exit code 2: a file cannot be read, or there is nothing to read.
set -eu
folder=${1:-.}
keys='gh[pousr]_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{60}|s[k]-(ant|proj|svcacct)-[A-Za-z0-9_-]{20}'
keys="$keys|(AKIA|ASIA)[0-9A-Z]{16}|AIza[A-Za-z0-9_-]{35}|xox[abprs]-[A-Za-z0-9-]{20}|[rs]k_live_[A-Za-z0-9]{20}"
keys="$keys|-----BEGIN [A-Z ]*PRIVATE KEY( BLOCK)?-----"
for tool in git tr grep; do
  command -v "$tool" > /dev/null || { echo "no-secrets: there is no $tool here" >&2; exit 2; }
done
# One name on each line. A name with a line break in it is not found below, and that is red.
names=$(git -C "$folder" ls-files -z --cached --others --exclude-standard | tr '\n\000' '\001\n')
[ -n "$names" ] || { echo "no-secrets: there is no file to read" >&2; exit 2; }
files=0
code=0
while IFS= read -r name; do
  [ -f "$folder/$name" ] && [ -r "$folder/$name" ] || { echo "no-secrets: cannot read $name" >&2; exit 2; }
  files=$((files + 1))
  # UTF-16 writes a zero byte beside each letter of a key. Without the zero bytes it is plain text.
  tr -d '\000' < "$folder/$name" | LC_ALL=C grep -aE -e "$keys" > /dev/null && found=0 || found=$?
  case $found in
    0) echo "a key stands in $name" >&2; code=1 ;;
    1) ;;
    *) echo "no-secrets: the search in $name failed" >&2; exit 2 ;;
  esac
done << EOF
$names
EOF
[ "$code" -eq 0 ] || exit 1
echo "no keys found in $files files"

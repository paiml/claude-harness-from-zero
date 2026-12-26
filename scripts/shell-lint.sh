#!/bin/sh
# Reads every shell file of this repo with bashrs. An error is red. Warnings are counted and shown.
#   sh scripts/shell-lint.sh [folder]
# Exit 0: no error. Exit 1: an error. Exit 2: nothing was measured.
# Before each run bashrs gets a script with a planted fault. If it does not refuse that one, nothing was measured.
set -eu
folder=${1:-.}
version=8.1.0
have=$(bashrs --version | sed -n '1s/^bashrs \([0-9.]*\).*/\1/p') || have=
[ "$have" = "$version" ] || { echo "shell-lint: needs bashrs $version (cargo install --locked bashrs --version $version)" >&2; exit 2; }
work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT
# A shell file has a name with .sh at the end, or a first line that names a shell. New files count too.
git -C "$folder" ls-files --cached --others --exclude-standard '*.sh' > "$work/names"
git -C "$folder" grep --untracked --no-color -nIE '^#!.*[/ ](ba|da|k|z)?sh( |$)' | sed -n 's/:1:#!.*//p' >> "$work/names" || true
sort -u "$work/names" > "$work/files"
# Writes the report of a file. The exit code of bashrs is 1 for warnings and 2 for errors, so the numbers come from the report.
read_file() {
  bashrs lint --no-ignore --format json "$1" > "$work/out" 2> /dev/null || true
  sed -n '/^{/,$p' "$work/out" > "$work/report"
}
count() {
  jq -e ".summary.$1" "$work/report"
}
printf '#!/bin/sh\neval "$1"\n' > "$work/planted.sh"
read_file "$work/planted.sh"
[ "$(count errors)" -gt 0 ] || { echo "shell-lint: bashrs did not refuse the planted fault" >&2; exit 2; }

errors=0
warnings=0
files=0
while IFS= read -r file; do
  read_file "$folder/$file"
  e=$(count errors) && w=$(count warnings) || { echo "shell-lint: no report for $file" >&2; exit 2; }
  jq -r '.diagnostics[] | select(.severity == "error") | "\(.code) in line \(.span.start_line): \(.message)"' "$work/report" | sed "s|^|error in $file: |" >&2
  echo "$file: $e errors, $w warnings"
  errors=$((errors + e))
  warnings=$((warnings + w))
  files=$((files + 1))
done < "$work/files"
[ "$files" -gt 0 ] || { echo "shell-lint: there is no shell file to read" >&2; exit 2; }
echo "bashrs $version: $files shell files, $errors errors, $warnings warnings"
[ "$errors" -eq 0 ]

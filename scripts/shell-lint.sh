#!/bin/sh
# Reads every shell file of this repo: first the shell itself (sh -n), then bashrs. An error is red. Warnings are counted.
#   sh scripts/shell-lint.sh [folder]
# Exit 0: no error. Exit 1: an error. Exit 2: nothing was measured.
# A comment that switches a rule off is red too, if scripts/shell-lint-allowed.txt does not hold it with a reason.
# Before each run bashrs gets a script with a planted fault. If it does not refuse that one, nothing was measured.
set -eu
folder=${1:-.}
version=8.1.0
stop() {
  echo "shell-lint: $1" >&2
  exit 2
}
have=$(bashrs --version | sed -n '1s/^bashrs \([^ ]*\).*/\1/p') || have=
[ "$have" = "$version" ] || stop "needs bashrs $version (cargo install --locked bashrs --version $version)"
work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT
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
[ "$(count errors)" -gt 0 ] || stop "bashrs did not refuse the planted fault"

errors=0
warnings=0
files=0
error() {
  echo "error in $file: $1" >&2
  errors=$((errors + 1))
}
# One name on each line. A name with a line break in it is not found below, and that is red.
git -C "$folder" ls-files -z --cached --others --exclude-standard | tr '\n\000' '\001\n' > "$work/names"
while IFS= read -r file; do
  [ -f "$folder/$file" ] && [ -r "$folder/$file" ] || stop "cannot read $file"
  # A shell file has a name with .sh at the end, or a first line that names a shell.
  shell=$(head -n 1 "$folder/$file" | tr -d '\000\r' | LC_ALL=C sed -nE 's/^#!.*[/ ]((ba|da|k|z)?sh)([[:space:]].*)?$/\1/p')
  case $file in *.sh) shell=${shell:-sh} ;; esac
  [ -n "$shell" ] || continue
  files=$((files + 1))
  command -v "$shell" > /dev/null || stop "there is no $shell here to read $file"
  "$shell" -n "$folder/$file" 2> "$work/out" || error "$shell cannot read it: $(sed -n 1p "$work/out")"
  read_file "$folder/$file"
  e=$(count errors) && w=$(count warnings) || stop "no report for $file"
  jq -r '.diagnostics[] | select(.severity == "error") | "\(.code) in line \(.span.start_line): \(.message)"' "$work/report" > "$work/out"
  while IFS= read -r line; do echo "error in $file: $line" >&2; done < "$work/out"
  echo "$file: $e errors, $w warnings"
  errors=$((errors + e))
  warnings=$((warnings + w))
  # A blank after the = counts too, so each such comment is read up to the end of its line.
  LC_ALL=C sed -nE 's/^.*(bashrs|shellcheck)[[:space:]]+(disable[a-z-]*)[[:space:]]*(=[[:space:]]*)?/\2 /p' "$folder/$file" > "$work/out"
  while IFS= read -r off; do
    # A line of the list is: FILE COMMENT: REASON. The reason has ten signs or more.
    KEY="$file $off: " awk 'index($0, ENVIRON["KEY"]) == 1 && length($0) >= length(ENVIRON["KEY"]) + 10 { found = 1 } END { exit !found }' \
      "$folder/scripts/shell-lint-allowed.txt" 2> /dev/null || error "a comment switches a rule off ($off), and the list of allowed ones does not say why"
  done < "$work/out"
done < "$work/names"
[ "$files" -gt 0 ] || stop "there is no shell file to read"
echo "bashrs $version: $files shell files, $errors errors, $warnings warnings"
[ "$errors" -eq 0 ]

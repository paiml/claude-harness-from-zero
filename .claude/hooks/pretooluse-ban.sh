#!/bin/sh
# PreToolUse hook: refuse a banned shell command before it runs.
#
# Claude Code passes the pending tool call as JSON on stdin. Exit code 2 blocks the
# call and sends stderr back to Claude, so it can pick another way. Exit 0 allows it.
# Every banned command adds a line to a log so the harness can be measured (see L11).
#
# This is a list, not a wall: it reads plain commands. It does not know what a script or a variable does.
# It also refuses some harmless commands with a banned text in them, like grep "zsh|bash" notes.txt.
dir=$(dirname "$0")
log=${CLAUDE_REFUSAL_LOG:-.claude/refusals.log}
input=$(cat)

blind() {
  echo "BLOCKED by the PreToolUse hook: it cannot read $1, so it lets nothing through." >&2
  exit 2
}
[ -r "$dir/banned.txt" ] || blind "banned.txt"

# Step 1: take the command out of the JSON, and write each simple command on a line of its own.
commands=$(printf '%s\n' "$input" | awk '
  { json = json $0 "\n" }
  END {
    # Inside a JSON text every quote has a \ before it, so "command": can only be the name.
    if (!match(json, /"command"[ \t\r\n]*:[ \t\r\n]*"/)) exit 1
    json = substr(json, RSTART + RLENGTH)
    while (match(json, /^[^"\\]*\\/)) {
      c = c substr(json, 1, RLENGTH - 1)
      sign = substr(json, RLENGTH + 1, 1)
      json = substr(json, RLENGTH + 2)
      if (sign == "n") sign = "\n"
      else if (sign ~ /[bfrt]/) sign = " "
      else if (sign == "u") {
        hex = "0123456789abcdef"
        code = tolower(substr(json, 1, 4))
        json = substr(json, 5)
        code = (code ~ /^00[0-7]/) ? 16 * index(hex, substr(code, 3, 1)) + index(hex, substr(code, 4, 1)) - 17 : 63
        sign = (code == 10) ? "\n" : (code < 32) ? " " : sprintf("%c", code)
      }
      c = c sign
    }
    if (!match(json, /^[^"]*"/)) exit 1
    c = c substr(json, 1, RLENGTH - 1)

    # A message is text, not a command: -m "...", and the lines between cat <<"EOF" and EOF.
    while (match(c, /cat <<-?[ \t]*["\047]EOF["\047]/)) {
      start = substr(c, 1, RSTART - 1) "cat "; rest = substr(c, RSTART + RLENGTH)
      if (!match(rest, /\n[ \t]*EOF/)) break
      c = start substr(rest, 1, index(rest, "\n") - 1) substr(rest, RSTART + RLENGTH)
    }
    gsub(/\\\\/, "x", c)                              # \\ is only a sign
    gsub(/\\\n/, "", c)                               # a \ at the end: the command goes on
    gsub(/ (-[a-z]*m|--message)[ =]*("([^"\\$`]|\\.)*"|\047[^\047]*\047)/, " -m text", c)
    gsub(/["\047\\]/, "", c)                          # rm -"r"f is rm -rf
    gsub(/[0-9]*[<>]+&?[0-9]*|&>+/, " ", c)           # sh</dev/null is sh; the & of 2>&1 ends no command
    while (match(c, /[$<>]?\([^()]*\)|`[^`]*`/)) {    # $(...) is a command of its own
      inner = substr(c, RSTART, RLENGTH)
      gsub(/^[$<>]|[()`]/, "", inner)
      c = substr(c, 1, RSTART - 1) "x" substr(c, RSTART + RLENGTH) "\n" inner
    }
    gsub(/\|\||[;()`]/, "\n", c)
    gsub(/\|&?[ \t\n]*(sudo +(-[^ ]+ +)*)?/, "\n| ", c) # a line with | in front reads from a pipe, with sudo or not
    gsub(/&/, "\n", c)
    print c
  }
') || blind "the call"

# Step 2: compare one line of the list with them. One word alone is plain text and may stand anywhere. In a longer line
# the names stand side by side, and the options stand anywhere behind them: rm -rf is also rm -r build --force.
is_banned_by() {
  printf '%s\n' "$commands" | BANNED=$1 awk '
    BEGIN {
      ban = ENVIRON["BANNED"]
      many = split(ban, want, " ")
      while (names < many && want[names + 1] !~ /^-/) names++
    }
    many == 1 && names == 1 { if (index($0, ban)) found = 1; next }
    {
      for (at = 1; at + names <= NF + 1; at++) {
        for (i = 1; i <= names; i++) {
          word = $(at + i - 1)
          if (word != want[i]) sub(/^.*\//, "", word)         # /bin/rm is rm
          if (word != want[i]) break
        }
        if (i <= names) continue
        words = " "
        letters = plus = ""
        for (i = at + names; i <= NF && $i != "--"; i++) {
          words = words $i " "
          if ($i ~ /^-[^-]/) letters = letters $i
          if ($i ~ /^\+./) plus = 1
        }
        if (words ~ / --recursive / || letters ~ /R/) letters = letters "r"
        if (words ~ / --force /) letters = letters "f"
        missing = 0
        for (i = names + 1; i <= many; i++) {
          if (want[i] !~ /^-[^-]/) { if (!index(words, " " want[i] " ")) missing = 1 }
          else for (k = 2; k <= length(want[i]); k++) if (!index(letters, substr(want[i], k, 1))) missing = 1
        }
        if (plus && ban ~ /^git push (--force|-f)$/) missing = 0  # git push origin +main forces too
        if (!missing) found = 1
      }
    }
    END { exit !found }
  '
}

while IFS= read -r banned || [ -n "$banned" ]; do
  case $banned in '' | '#'*) continue ;; esac
  if is_banned_by "$banned"; then
    printf 'BLOCKED by the PreToolUse hook: "%s" is banned here (see .claude/hooks/banned.txt).\n' "$banned" >&2
    printf '%s\tpretooluse\t%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$banned" >> "$log"
    exit 2
  fi
done < "$dir/banned.txt"
exit 0

#!/bin/sh
# PreToolUse hook: refuse a banned shell command before it runs.
#
# Claude Code passes the pending tool call as JSON on stdin. Exit code 2 blocks the
# call and sends stderr back to Claude, so it can pick another way. Exit 0 allows it.
# Every banned command adds a line to a log so the harness can be measured (see L11).
#
# This is a list, not a wall: it reads plain commands. It does not know what a script or a variable does.
# It also refuses some harmless commands with a banned text in them, like grep "rm -rf" notes.txt.
dir=$(dirname "$0")
log=${CLAUDE_REFUSAL_LOG:-.claude/refusals.log}
input=$(cat)

blind() {
  echo "BLOCKED by the PreToolUse hook: it cannot read $1, so it lets nothing through." >&2
  exit 2
}
[ -r "$dir/banned.txt" ] || blind "banned.txt"
# A hook that runs too long blocks nothing. So a very long call is refused at once.
[ "${#input}" -le 100000 ] || blind "a call of more than 100000 signs"

# Step 1: take the command out of the JSON, and write each simple command on a line of its own.
commands=$(printf '%s\n' "$input" | LC_ALL=C awk '
  { json = json $0 "\n" }
  END {
    # Inside a JSON text every quote has a \ before it, so "command": can only be the name.
    if (!match(json, /"command"[ \t\r\n]*:[ \t\r\n]*"/)) exit 1
    many = split(substr(json, RSTART + RLENGTH), part, "\\")
    for (n = 1; n <= many; n++) {
      text = part[n]
      if (n > 1) {
        sign = substr(text, 1, 1)
        text = substr(text, 2)
        if (sign == "") { sign = "\\"; text = part[++n] }
        else if (sign == "n") sign = "\n"
        else if (sign ~ /[bfrt]/) sign = " "
        else if (sign == "u") {
          hex = "0123456789abcdef"
          code = tolower(substr(text, 1, 4))
          text = substr(text, 5)
          code = (code ~ /^00[0-7]/) ? 16 * index(hex, substr(code, 3, 1)) + index(hex, substr(code, 4, 1)) - 17 : 63
          sign = (code == 10) ? "\n" : (code < 32) ? " " : sprintf("%c", code)
        }
        c = c sign
      }
      end = index(text, "\"")
      if (end) { c = c substr(text, 1, end - 1); break }
      c = c text
    }
    if (!end) exit 1

    # The lines between <<"EOF" and EOF count as commands, unless git or gh gets them as a message:
    # -m "$(cat <<"EOF"  or  -F - <<"EOF". So each one is looked at with the end of the text before it.
    says = "^[ \t(]*([A-Za-z_]+=[^ \t]*[ \t]+)*(git|gh)[ \t]"
    out = ""
    while (match(c, /(cat )?<<-?[ \t]*["\047]EOF["\047]/)) {
      out = out substr(c, 1, RSTART - 1)
      word = substr(c, RSTART, RLENGTH)
      rest = substr(c, RSTART + RLENGTH)
      line = substr(out, length(out) > 2000 ? length(out) - 2000 : 1)
      gsub(/"[^"]*"|\047[^\047]*\047/, "", line)       # the # in "close #12" starts no comment
      sub(/^.*[\n;&|]/, "", line)
      message = (word ~ /^cat/) ? "[ \t](-[A-Za-z]*[mb]|--(message|body|notes))[ \t=]*\"?[$][(]$" : "[ \t](-F|--(body-|notes-)?file)[ \t=]*-[ \t]*$"
      if (line ~ says && line !~ /[ \t]#/ && line ~ message && match(rest, /\n[ \t]*EOF/)) {
        word = "cat " substr(rest, 1, index(rest, "\n") - 1)
        rest = substr(rest, RSTART + RLENGTH)
      }
      out = out word
      c = rest
    }
    # Now sign by sign as the shell reads it: a \ with its sign, a text in quotes, or a comment up to the next special sign.
    rest = "\n" out c; c = line = ""
    while (match(rest, /\\.|"([^"\\]|\\.)*"|\047[^\047]*\047|[ \t\n;&|()]#[^"\047`$\\;&|\n]*/)) {
      word = substr(rest, 1, RSTART - 1)
      c = c word
      if (word ~ /[\n;&|()]/) { line = word; sub(/^.*[\n;&|()]/, "", line) }
      else if (length(line) < 200) line = line word    # line is the start of this command
      word = substr(rest, RSTART, RLENGTH)
      rest = substr(rest, RSTART + RLENGTH)
      before = substr(c, length(c) > 20 ? length(c) - 20 : 1)
      runs = word ~ /^".*(\$\(|`)/
      if (word ~ /^\\/) word = (word == "\\\n") ? "" : (word ~ /[A-Za-z0-9-]/) ? substr(word, 2) : "_"
      else if (word !~ /^["\047]/) { word = substr(word, 1, 1); if (word !~ /[ \t]/) line = "" }
      else if (!runs && line ~ says && before ~ /[ \t](-[A-Za-z]*[mbt]|--(message|body|title|notes))[ \t=]*$/) word = "text"
      else if (!runs && before !~ /[ \t\n;&|()]eval([ \t]+--)?[ \t]*$/ && \
               !(line ~ /(^|[ \t\/])(ba|da|k|z)?sh[ \t]/ && before ~ /[ \t]-[a-z]*c[a-z]*([ \t]+--)?[ \t]*$/)) { # "a|b" is no pipe
        gsub(/\|/, "\001", word); gsub(/\001[ \t]/, "| ", word); gsub(/\001/, "_", word)
      }
      c = c word
    }
    c = c rest
    gsub(/["\047\\]/, "", c)                          # rm -"r"f is rm -rf
    gsub(/[0-9]*[<>]+&?[0-9]*|&>+/, " ", c)           # sh</dev/null is sh; the & of 2>&1 ends no command
    while (match(c, /[$<>]?\([^()]*\)|`[^`]*`/)) {    # $(...) is a command of its own
      inner = substr(c, RSTART, RLENGTH)
      gsub(/^[$<>]|[()`]/, "", inner)
      c = substr(c, 1, RSTART - 1) "x" substr(c, RSTART + RLENGTH) "\n" inner
    }
    gsub(/\|\||[;()`]/, "\n", c)
    # A line with | in front reads from a pipe. sudo and env before the command are left out, with their short options.
    gsub(/\|&?[ \t\n]*(([^ \t\n]*\/)?(sudo|env)[ \t]+((-([A-Za-z]*[CTUgprtu][ \t]+)?[^ \t\n]+|[A-Za-z_]+=[^ \t\n]*)[ \t]+)*)*/, "\n| ", c)
    gsub(/&/, "\n", c)
    print c
  }
') || blind "the call"

# Step 2: compare one line of the list with them. A name alone is plain text and may stand inside a word. Else each word
# must be there whole: names side by side, options anywhere behind them. So rm -rf is also rm -r build --force.
is_banned_by() {
  printf '%s\n' "$commands" | BANNED=$1 LC_ALL=C awk '
    BEGIN {
      ban = ENVIRON["BANNED"]
      many = split(ban, want, " ")
      while (names < many && want[names + 1] !~ /^-/) names++
      forces = ban ~ /^git push (--force|-f)$/
    }
    function start_again() { open = !names; split("", seen) }
    function compare() {
      if (!open || (names && ("--cached" in seen))) return    # git rm --cached deletes no file, and rm does not know it
      if (("--recursive" in seen) || ("R" in seen)) seen["r"]
      if ("--force" in seen) seen["f"]
      for (i = names + 1; i <= many; i++) {
        if (want[i] !~ /^-[^-]/) { if (!(want[i] in seen)) return }
        else for (k = 2; k <= length(want[i]); k++) if (!(substr(want[i], k, 1) in seen)) return
      }
      found = 1
    }
    many == 1 && names == 1 { if (index($0, ban)) found = 1; next }
    {
      start_again()
      for (at = 1; at <= NF; at++) {
        for (i = at < names ? names + 2 : 1; i <= names; i++) {
          word = $(at - names + i)
          if (word != want[i]) sub(/^.*[\/=!]/, "", word)     # /bin/rm is rm, --exec=rm and !rm too
          if (word != want[i]) i = names + 1
        }
        if (names && i == names + 1) open = 1
        else if (names && $at == "--") { compare(); start_again() }
        else if (open && $at ~ /^--/) seen[$at]
        else if (open && $at ~ /^-/) for (k = 2; k <= length($at); k++) seen[substr($at, k, 1)]
        else if (open && forces && $at ~ /^\+./) found = 1    # git push origin +main forces too
      }
      compare()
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

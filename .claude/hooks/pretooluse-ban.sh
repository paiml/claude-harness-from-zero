#!/bin/sh
# PreToolUse hook: refuse a banned shell command before it runs.
#
# Claude Code passes the pending tool call as JSON on stdin. Exit code 2 blocks the
# call and sends stderr back to Claude, so it can pick another way. Exit 0 allows it.
# Every refusal is appended to a log so the harness can be measured (see L11).
#
# The hook reads the whole text of the call. So it also stops a message or a comment that names a banned command.
# It is a guard rail, not a sandbox: a script or a variable gets round it.
dir=$(dirname "$0")
log=${CLAUDE_REFUSAL_LOG:-.claude/refusals.log}
input=$(cat)

blind() {
  echo "BLOCKED by the PreToolUse hook: it cannot read $1, so it lets nothing through." >&2
  exit 2
}
case $input in *'"command"'*) ;; *) blind "the call" ;; esac
[ -r "$dir/banned.txt" ] || blind "banned.txt"

# The text as it stands, but --force-with-lease is not --force, and || is no pipe.
plain=$(printf '%s\n' "$input" | LC_ALL=C sed -e 's/--force-[a-z-]*//g' -e 's/||/;/g')

# The text without quotes, and each simple command on a line of its own. A line with | in front reads from a pipe.
# The | in "zsh|bash" and in s|a|b| is no pipe: a quote or another | follows its word. In YAML, "run: |" is none either.
commands=$(printf '%s\n' "$input" | LC_ALL=C sed -e 's/"[,}]/;/g' -e 's/\\\\\\n//g' -e 's/\\\\//g' -e 's/\\t/ /g' -e 's/||/;/g' \
  -e 's/|&/| /g' -e 's/\(\\n *-\) *|/\1:|/g' -e 's/\([^: ] *\)| *\(\\[nr] *\)\{1,\}/\1| /g' -e 's/\\[nr]/;/g' -e 's/[0-9]*>&[0-9]*/ /g' \
  -e 's/|\([^ |]\{1,\}\)|\([^ ]\)/_\1_\2/g' -e 's/|\([^ |"'\'']\{1,\}\\*["'\'']\)/_\1/g' \
  -e 's/["'\''\\]//g' -e 's/[][{}<>]/ /g' | tr ';&()`' '\n\n\n\n\n' | sed 's/|/\n| /g')

is_banned_by() {
  # First the line of the list as plain text. "| sha256sum" is not "| sh": no letter and no digit may follow.
  case $1 in
    '|'*) case $plain in *"$1"[!A-Za-z0-9_]*) return 0 ;; esac ;;
    *) case $plain in *"$1"*) return 0 ;; esac ;;
  esac
  # Then word by word: the names side by side, and the options anywhere behind them, joined or apart.
  printf '%s\n' "$commands" | BANNED=$1 LC_ALL=C awk '
    BEGIN { many = split(ENVIRON["BANNED"], want, " "); while (names < many && want[names + 1] !~ /^-/) names++ }
    {
      # sudo and env stand in front of the command, with their options.
      from = 2
      if ($1 == "|") while ($from ~ /^([^ ]*\/)?(sudo|env)$|^-|=/) from += ($from ~ /^-[A-Za-z]*[gu]$/) ? 2 : 1
      split("", seen); have = 0
      for (at = 1; at <= NF && !($at == "--" && have == names); at = (at == 1) ? from : at + 1) {
        word = $at
        if (word ~ /^--/) seen[word]
        else if (word ~ /^-/) for (k = 2; k <= length(word); k++) seen["-" substr(word, k, 1)]
        else if (word ~ /^\+./ && want[2] == "push") seen["--force"]    # git push origin +main forces too
        sub(/^.*[^A-Za-z0-9_|.-]/, "", word)                            # /bin/rm is rm, but install.sh is not sh
        if (have < names) have = (word == want[have + 1]) ? have + 1 : (word == want[1])
        if (have == 0 && names) split("", seen)
      }
      if (have < names || "--cached" in seen) next                      # git rm --cached deletes no file
      if ("--recursive" in seen || "-R" in seen) seen["-r"]
      if ("--force" in seen) seen["-f"]
      for (i = names + 1; i <= many; i++) {
        if (want[i] ~ /^--/) { if (!(want[i] in seen)) next }
        else for (k = 2; k <= length(want[i]); k++) if (!("-" substr(want[i], k, 1) in seen)) next
      }
      found = 1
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

NAME ?= scratch
WT   ?= ../tasks-claude-$(NAME)

.PHONY: gate check tags claude-worktree claude-worktree-clean

gate: check
	sh scripts/coverage-gate.sh

# The demos of the lessons need the lesson tags. Get them, and the whole history, when this clone has less.
LESSON_TAGS = $(addprefix refs/tags/L,01 02 03 04 05 06 07 08 09 10 11 12)
tags:
	[ -z "$$(git rev-parse --show-prefix)" ] || { echo "this folder is not a git clone of its own" >&2; exit 1; }
	if [ "$$(git rev-parse --is-shallow-repository)" = true ]; then git fetch --unshallow --tags --no-prune origin; fi
	git show-ref -q --verify $(LESSON_TAGS) || git fetch --tags --no-prune origin
	git show-ref -q --verify $(LESSON_TAGS) || { echo "a lesson tag (L01 to L12) is missing, also on origin" >&2; exit 1; }

check: tags
	cargo fmt --all -- --check
	cargo clippy --all-targets -- -D warnings
	cargo test
	sh scripts/receipt.sh

# Run Claude Code in a throwaway git worktree, so a bad session cannot touch your checkout.
#   make claude-worktree NAME=try-it
claude-worktree:
	git worktree add -b claude/$(NAME) $(WT)
	cd $(WT) && claude

# Throw the worktree and its branch away.
claude-worktree-clean:
	git worktree remove --force $(WT)
	git branch -D claude/$(NAME)

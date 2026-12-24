NAME ?= scratch
WT   ?= ../tasks-claude-$(NAME)

.PHONY: gate check tags claude-worktree claude-worktree-clean

gate: check
	sh scripts/coverage-gate.sh

# The demos run at the lesson tags. Fetch them, and the whole history, when this clone has less.
tags:
	if [ "$$(git rev-parse --is-shallow-repository)" = true ]; then git fetch -q --tags --unshallow; fi
	git rev-parse -q --verify L12 > /dev/null || git fetch -q --tags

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

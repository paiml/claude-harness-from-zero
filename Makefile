NAME ?= scratch
WT   ?= ../tasks-claude-$(NAME)

.PHONY: gate check history claude-worktree claude-worktree-clean

gate: check
	sh scripts/coverage-gate.sh

# A shallow clone, like the one of the CI, has no lesson tags. Get all branches with their whole history; the tags on them come too.
history:
	if [ -e .git ] && [ "$$(git rev-parse --is-shallow-repository)" = true ]; then \
	  git fetch --unshallow --no-prune --refmap= origin '+refs/heads/*:refs/remotes/origin/*'; fi

check: history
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

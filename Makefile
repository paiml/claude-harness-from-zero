NAME ?= scratch
WT   ?= ../tasks-claude-$(NAME)

.PHONY: gate check claude-worktree claude-worktree-clean

gate: check
	sh scripts/coverage-gate.sh

check:
	cargo fmt --all -- --check
	cargo clippy --all-targets -- -D warnings
	cargo test
	sh scripts/receipt.sh
	cargo fmt --manifest-path proof/Cargo.toml --all -- --check
	cargo clippy --manifest-path proof/Cargo.toml --all-targets --locked -- -D warnings
	cargo test --manifest-path proof/Cargo.toml --locked

# Run Claude Code in a throwaway git worktree, so a bad session cannot touch your checkout.
#   make claude-worktree NAME=try-it
claude-worktree:
	git worktree add -b claude/$(NAME) $(WT)
	cd $(WT) && claude

# Throw the worktree and its branch away.
claude-worktree-clean:
	git worktree remove --force $(WT)
	git branch -D claude/$(NAME)

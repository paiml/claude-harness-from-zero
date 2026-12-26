NAME ?= scratch
WT   ?= ../tasks-claude-$(NAME)

.PHONY: gate check history claude-worktree claude-worktree-clean

gate: check
	sh scripts/shell-lint.sh
	sh scripts/coverage-gate.sh

# A shallow clone, like the one of the CI, has no lesson tags: get all branches with their history. No answer from git is an error.
history:
	[ ! -e .git ] || case "$$(git rev-parse --is-shallow-repository)" in false) ;; \
	true) git fetch --unshallow --no-prune --refmap= origin "+refs/heads/*:refs/remotes/origin/*" ;; *) exit 1 ;; esac

check: history
	cargo fmt --all -- --check
	cargo clippy --all-targets -- -D warnings
	cargo test
	sh scripts/receipt.sh
	cargo fmt --manifest-path proof/Cargo.toml --all -- --check
	cargo clippy --manifest-path proof/Cargo.toml --workspace --all-targets --locked -- -D warnings
	cargo test --manifest-path proof/Cargo.toml --workspace --locked
	cargo run --manifest-path proof/Cargo.toml --locked -- demos

# Run Claude Code in a throwaway git worktree, so a bad session cannot touch your checkout.
#   make claude-worktree NAME=try-it
claude-worktree:
	git worktree add -b claude/$(NAME) $(WT)
	cd $(WT) && claude

# Throw the worktree and its branch away.
claude-worktree-clean:
	git worktree remove --force $(WT)
	git branch -D claude/$(NAME)

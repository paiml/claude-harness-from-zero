# Coursera Labs image for C1: Claude Code Harness Engineering (PreToolUse Gate).
# Lightweight, offline-capable POSIX + Rust workspace; never includes solution/.
FROM rust:1-slim-bookworm

ENV CARGO_TERM_COLOR=never
ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update \
    && apt-get install -y --no-install-recommends jq git ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -m -s /bin/bash learner

WORKDIR /home/learner/lab

COPY --chown=learner:learner starter/ ./starter/
COPY --chown=learner:learner planted/ ./planted/
COPY --chown=learner:learner check.sh ./check.sh
COPY --chown=learner:learner README.md ./README.md
COPY --chown=learner:learner .vscode/ ./.vscode/

RUN chmod +x /home/learner/lab/check.sh \
    /home/learner/lab/starter/.claude/hooks/stop-tests-green.sh

USER learner

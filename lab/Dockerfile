# Coursera Labs image for C1: Claude Code Harness Engineering (PreToolUse Gate).
# Digest-pinned POSIX + Rust workspace for the shell/jq PreToolUse hook lab.
# Learner container ships only starter/ and planted/ (never solution/);
# learners run `./check.sh` inside the container, while `check.sh --self-test`
# runs in a repository checkout where `lab/solution/` lives.
#
# Tool manifest (all verified present below):
#   - Base image (rust:1.95-slim): sh, bash, cargo, rustc, mktemp, cp, rm, cat,
#     tr, head, env, dirname, pwd, chmod, mkdir, printf, date
#   - Installed via apt-get: jq, git, ca-certificates
#   - The base image digest is an OCI index; `docker buildx imagetools inspect` on it lists
#     linux/amd64 and linux/arm64/v8 manifests, and the loop below also runs cargo, rustc and
#     jq, so a tool that is on PATH but does not run fails the build.
FROM rust:1.95-slim@sha256:e14e87345b4d5964ddcc3491d27ee046a0f23820f340c3c1e24da6880141f7c0

ENV CARGO_TERM_COLOR=never
ENV CARGO_HOME=/home/learner/.cargo
ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update \
    && apt-get install -y --no-install-recommends jq git ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -m -s /bin/bash learner \
    && mkdir -p /home/learner/.cargo \
    && chown -R learner:learner /home/learner/.cargo

# Verify every tool called by lab/check.sh is present in the image.
RUN for tool in sh bash cargo rustc jq git mktemp cp rm cat tr head env dirname pwd chmod mkdir printf date; do \
      command -v "$tool" >/dev/null 2>&1 || { echo "missing required tool: $tool" >&2; exit 1; }; \
    done \
    && cargo --version && rustc --version && jq --version

WORKDIR /home/learner/lab

COPY --chown=learner:learner starter/ ./starter/
COPY --chown=learner:learner planted/ ./planted/
COPY --chown=learner:learner check.sh ./check.sh
COPY --chown=learner:learner README.md ./README.md
# Coursera Labs VS Code setting to open README.md in markdown preview.
COPY --chown=learner:learner .vscode/ ./.vscode/

RUN chmod +x /home/learner/lab/check.sh \
    /home/learner/lab/starter/.claude/hooks/stop-tests-green.sh

USER learner

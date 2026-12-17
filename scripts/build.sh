#!/bin/sh
# Build TestingIA: the single Rust binary that serves the frontend and both
# module APIs.
#
# There is no frontend build step (plain HTML/CSS/JS by design), so this
# script's job is to verify prerequisites and architectural rules, then to
# build the binary. Every step echoes what it runs: reading this output is
# the tour of the toolchain.

set -eu

step() {
    printf '\n==> %s\n' "$1"
}

run() {
    printf '+ %s\n' "$*"
    "$@"
}

REPOSITORY_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$REPOSITORY_ROOT"

step "1/3 Check prerequisites"
run command -v cargo
run cargo --version

step "2/3 Enforce module boundaries in the frontend"
# Modules must not reach into each other: a greeting file must never mention
# the world module and vice versa. Only the shell (app.js, index.html) may
# know both.
if grep -rni "world" frontend/greeting; then
    echo "Boundary violation: the greeting frontend references the world module." >&2
    exit 1
fi
if grep -rni "greeting" frontend/world; then
    echo "Boundary violation: the world frontend references the greeting module." >&2
    exit 1
fi
echo "OK: greeting/ and world/ reference only themselves."

step "3/3 Build the single binary (cargo)"
run cargo build

printf '\nBuild complete. Run "./scripts/dev.sh" to start the application.\n'

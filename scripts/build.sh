#!/bin/sh
# Build TestingIA: the Angular frontend (one library per module, plus the
# shell) and the single Rust binary that serves it together with both module
# APIs.
#
# Every step echoes the command it runs: reading this output is the tour of
# the build toolchain. The build order matters: the shell application imports
# the two module libraries, so the libraries are type-checked as part of the
# shell build through the "paths" mapping in frontend/tsconfig.json, and the
# binary can only serve a frontend that has been built before it starts.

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

step "1/6 Check prerequisites"
run command -v cargo
run cargo --version
run command -v npm
run npm --version

step "2/6 Enforce module boundaries in the frontend"
# Modules must not reach into each other: a greeting file must never mention
# the world module and vice versa. Only the shell (projects/shell) may know
# both.
if grep -rni "world" frontend/projects/greeting/src; then
    echo "Boundary violation: the greeting library references the world module." >&2
    exit 1
fi
if grep -rni "greeting" frontend/projects/world/src; then
    echo "Boundary violation: the world library references the greeting module." >&2
    exit 1
fi
echo "OK: greeting/ and world/ reference only themselves."

step "3/6 Install the frontend dependencies"
cd frontend
if [ -f package-lock.json ]; then
    run npm ci
else
    run npm install
fi

step "4/6 Build the frontend (module libraries + shell, one bundle)"
run npx ng build shell

step "5/6 Build the greeting widget (the reusable Greeting UI for other-app/)"
run npx ng build greeting-widget

step "6/6 Build the single binary (cargo)"
cd "$REPOSITORY_ROOT"
run cargo build

printf '\nBuild complete. Run "./scripts/dev.sh" to start the application,\n'
printf 'then open http://localhost:8080 (or "node other-app/server.mjs" for the\n'
printf 'second application that reuses the Greeting UI).\n'

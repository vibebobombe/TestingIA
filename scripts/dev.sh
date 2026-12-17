#!/bin/sh
# Run TestingIA in development.
#
# Two processes run side by side:
# 1. The Rust binary, serving the module APIs on http://localhost:8080.
# 2. The Angular dev server (ng serve), serving the frontend on
#    http://localhost:4200 with live reload. A proxy configuration forwards
#    its /api calls to the Rust server, so both use the same URLs as in
#    production — no CORS, no hardcoded hosts.
#
# Open http://localhost:4200 for development; http://localhost:8080 serves
# the last production build.
#
# Environment variables (optional):
#   TESTINGIA_PORT             port of the Rust server (default: 8080)

set -eu

step() {
    printf '\n==> %s\n' "$1"
}

REPOSITORY_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

"$REPOSITORY_ROOT/scripts/build.sh"

step "Starting the API server (cargo run, port \${TESTINGIA_PORT:-8080})"
cd "$REPOSITORY_ROOT"
cargo run &
SERVER_PID=$!
trap 'kill "$SERVER_PID" 2>/dev/null || true' EXIT INT TERM

step "Starting the frontend dev server (ng serve, http://localhost:4200)"
cd frontend
npx ng serve shell --proxy-config proxy.conf.json

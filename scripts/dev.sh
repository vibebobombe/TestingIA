#!/bin/sh
# Run TestingIA locally.
#
# What happens, in order:
# 1. scripts/build.sh verifies prerequisites and module boundaries, and
#    builds the binary.
# 2. The single binary starts, serving both the frontend (from frontend/)
#    and the module APIs (under /api). No other process is needed: there is
#    no frontend build step and no separate web server.
#
# Environment variables (optional):
#   TESTINGIA_PORT             port to listen on (default: 8080)
#   TESTINGIA_FRONTEND_FOLDER  frontend folder to serve (default: frontend)

set -eu

REPOSITORY_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

"$REPOSITORY_ROOT/scripts/build.sh"

printf '\n==> Starting the application\n'
cd "$REPOSITORY_ROOT"
exec cargo run

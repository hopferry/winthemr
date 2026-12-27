#!/usr/bin/env bash
# Runs one heavy local command at a time, gently, and refuses when disk is low.
set -euo pipefail
cd "$(dirname "$0")/.."
free_mb=$(df -Pm . | awk 'NR==2{print $4}')
[ "$free_mb" -gt 2500 ] || { echo "Only ${free_mb} MB of disk left; use CI instead." >&2; exit 1; }
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}" CARGO_TERM_COLOR=never
exec flock "${TMPDIR:-/tmp}/winthemr-check.lock" nice -n 10 "$@"

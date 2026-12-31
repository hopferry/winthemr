#!/usr/bin/env bash
# Runs one heavy local command at a time, gently. When disk is low it first
# clears our own build output (target/, which cargo makes again), and refuses
# if that is not enough.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}" CARGO_TERM_COLOR=never CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
exec 9>"${TMPDIR:-/tmp}/winthemr-check.lock"
flock 9
free_mb() { df -Pm . | awk 'NR==2{print $4}'; }
if [ "$(free_mb)" -le 2500 ]; then
  echo "Disk is low; clearing target/." >&2
  rm -rf target/debug target/x86_64-pc-windows-gnu
  sync  # Some file systems only then give the space back.
fi
[ "$(free_mb)" -gt 2000 ] || { echo "Only $(free_mb) MB of disk left; use CI instead." >&2; exit 1; }
exec nice -n 10 "$@"

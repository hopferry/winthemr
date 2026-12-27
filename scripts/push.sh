#!/usr/bin/env bash
# Commits and pushes only the paths given: scripts/push.sh "message" path...
set -euo pipefail
cd "$(dirname "$0")/.."
msg=$1; shift
[ $# -gt 0 ] || { echo "Name the paths to commit." >&2; exit 1; }
exec 9>"${TMPDIR:-/tmp}/winthemr-push.lock"; flock 9
git add -A -- "$@"
if git diff --cached --quiet -- "$@"; then echo "Nothing to commit."; exit 0; fi
if git diff --cached -U0 -- "$@" | grep -qE 'dtn_[0-9a-f]{20}|gh[pousr]_[A-Za-z0-9]{30}|BEGIN [A-Z ]*PRIVATE KEY'; then
  git reset -q -- "$@"; echo "Refusing: that looks like a secret." >&2; exit 1
fi
git commit -q -m "$msg" -m "Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>" -- "$@"
git push -q origin HEAD:main
git log --oneline -1

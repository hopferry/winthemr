#!/usr/bin/env bash
# Paints pictures with GPT-6 Luna through the Codex CLI, several at a time.
#   art/tools/generate.sh art/raw/<theme>/<piece>...
# Each folder holds prompt.txt and, optionally, reference pictures named
# ref*.png or ref*.jpg. The result is out.png in the same folder; an existing
# one is kept, so running again only fills in what is missing.
# JOBS sets how many run at once (default 4). Uses the person's own Codex plan.
set -uo pipefail
[ $# -gt 0 ] || { sed -n '2,8p' "$0"; exit 1; }
one() {
  dir=$(cd "$1" && pwd) || exit 1
  [ -s "$dir/out.png" ] && { echo "keep  $1"; exit 0; }
  refs=(); for f in "$dir"/ref*.png "$dir"/ref*.jpg; do [ -e "$f" ] && refs+=(-i "$f"); done
  { echo 'Use your built-in image generation tool to make ONE image, then save it unchanged in the current folder as out.png.'
    echo 'Do not draw it with code, SVG or HTML, and do not edit it afterwards. Make nothing else.'
    [ ${#refs[@]} -gt 0 ] && echo 'The attached pictures are the style reference: match their medium, palette, light and level of detail.'
    echo; cat "$dir/prompt.txt"; } |
    timeout 420 codex exec -m gpt-6-luna -c 'model_reasoning_effort="medium"' --skip-git-repo-check --ephemeral \
      -s workspace-write -C "$dir" "${refs[@]}" -o "$dir/last.txt" - > "$dir/log.txt" 2>&1
  [ -s "$dir/out.png" ] && echo "done  $1" || { echo "FAIL  $1: $(tail -n 2 "$dir/log.txt" | tr '\n' ' ' | cut -c1-200)"; exit 1; }
}
export -f one
printf '%s\0' "$@" | xargs -0 -n1 -P "${JOBS:-4}" bash -c 'one "$0"'

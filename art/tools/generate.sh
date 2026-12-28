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
  # References are sent small: several megabytes at once make a slow line give up.
  refs=(); for f in "$dir"/ref*.png "$dir"/ref*.jpg; do
    [ -e "$f" ] || continue
    if [ "$(stat -c %s "$f")" -gt 600000 ]; then
      s="$dir/small-$(basename "${f%.*}").jpg"
      (cd "$TOOLS" && node -e 'import("sharp").then(({default:s})=>s(process.argv[1]).resize({width:1024,withoutEnlargement:true}).jpeg({quality:86}).toFile(process.argv[2]))' "$f" "$s") && f=$s
    fi
    refs+=(-i "$f")
  done
  { echo 'Use your built-in image generation tool to make ONE image. Do not draw it with code, SVG or HTML, and do not edit it afterwards.'
    echo 'Do not copy or save the file yourself; stop as soon as the tool has finished. Make nothing else.'
    [ ${#refs[@]} -gt 0 ] && echo 'The attached pictures are the style reference: match their medium, palette, light and level of detail.'
    echo; cat "$dir/prompt.txt"; } > "$dir/request.txt"
  : > "$dir/log.txt"
  timeout 900 codex exec -m gpt-6-luna -c 'model_reasoning_effort="medium"' --skip-git-repo-check \
    -s workspace-write -C "$dir" "${refs[@]}" -o "$dir/last.txt" - < "$dir/request.txt" > "$dir/log.txt" 2>&1 &
  pid=$!
  # Codex keeps every picture under its session id. Take it as soon as it is
  # whole, instead of paying for the agent to copy it.
  while :; do
    alive=1; kill -0 $pid 2>/dev/null || alive=0
    id=$(sed -n 's/^session id: //p' "$dir/log.txt" | head -1)
    for f in "${CODEX_HOME:-$HOME/.codex}/generated_images/${id:-none}"/*.png; do
      [ -s "$f" ] && tail -c 8 "$f" | grep -qa IEND && { cp "$f" "$dir/out.png"; kill $pid 2>/dev/null; break 2; }
    done
    [ $alive = 1 ] || break
    sleep 2
  done
  wait $pid 2>/dev/null
  [ -s "$dir/out.png" ] && echo "done  $1" || { echo "FAIL  $1: $(tail -n 2 "$dir/log.txt" | tr '\n' ' ' | cut -c1-200)"; exit 1; }
}
TOOLS=$(cd "$(dirname "$0")" && pwd); export TOOLS; export -f one
printf '%s\0' "$@" | xargs -0 -n1 -P "${JOBS:-4}" bash -c 'one "$0"'

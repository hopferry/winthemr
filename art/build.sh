#!/usr/bin/env bash
# Finished files of the painted worlds, from the raw pictures in art/raw.
#   art/build.sh [world...]      raw pictures are not in git, so this is mostly
#                                a record of how each file was made.
set -euo pipefail
cd "$(dirname "$0")/.."
P="node art/tools/process.mjs"
A=files,browser,mail,music,photos,video,notes,terminal,settings
B=store,games,chat,code,calendar,calculator,camera,documents,downloads
C=folder,trash,trashFull,map,clock,paint,weather,start,other
D=search,taskView,widgets,assistant,computer,network,access,snip,recorder
E=phone,help,news,todo,cloud,security,monitor,tools,remote
icons() { # world [options]
  local w=$1; shift
  $P icons "art/raw/$w/iconsa/out.png" "content/iconpacks/$w" $A "$@"
  $P icons "art/raw/$w/iconsb/out.png" "content/iconpacks/$w" $B "$@"
  $P icons "art/raw/$w/iconsc/out.png" "content/iconpacks/$w" $C "$@"
  windows_icons "$w"
}
# The parts of Windows itself, in every look.
windows_icons() { # world
  local w=$1; shift
  [ "$w" = pocket-harbour ] && set -- --pixels 7 # painted in slightly larger pixels
  $P icons "art/raw/$w/icons-4/out.png" "content/iconpacks/$w" $D "$@"
  $P icons "art/raw/$w/icons-5/out.png" "content/iconpacks/$w" $E "$@"
}

# Shadows, moving water, night: worked out from the cut files.
living() { rm -f art/raw/cut/$1-*; node art/tools/livingart.mjs "$1"; }

pocket-harbour() {
  local r=art/raw/pocket-harbour o=content/images/pocket-harbour
  icons pocket-harbour --pixels 6
  $P snap $r/bg/out.png $o/day.png 480x270 --colors 240
  $P snap $r/night/out.png $o/night.png 480x270 --colors 240
  $P sprites $r/cat/out.png $o/cat.png 4x3 --pixels 4.45
  $P sprites $r/gull/out.png $o/gull.png 4x3 --pixels 5.6
  $P sprites $r/boats/out.png $o/dinghy.png 3x2 --pixels 4.8 --only 0,3
  $P sprites $r/boats/out.png $o/trawler.png 3x2 --pixels 4.8 --only 1,4
  $P sprites $r/boats/out.png $o/rowboat.png 3x2 --pixels 4.8 --only 2
  for n in lemons:0 crate:1 pot:3 bucket:4 fish:8; do $P sprites $r/things/out.png $o/${n%:*}.png 3x3 --pixels 7.4 --only ${n#*:}; done
  living pocket-harbour
}

tide-pool() {
  local r=art/raw/tide-pool o=content/images/tide-pool
  icons tide-pool; $P icons $r/fix/out.png content/iconpacks/tide-pool terminal 1
  $P photo $r/bg/out.png $o/beach.jpg 2560x1440 --neutral 0.4
  $P sprites $r/crab/out.png $o/crab.png 4x3 --height 190
  $P sprites $r/life/out.png $o/anemone.png 4x3 --only 0,1,2 --cols 3 --middle --height 220
  $P sprites $r/life/out.png $o/anemone-green.png 4x3 --only 3 --cols 1 --height 200
  $P sprites $r/life/out.png $o/hermit-in.png 4x3 --only 6 --cols 1 --height 160
  $P sprites $r/hermit/out.png $o/hermit.png 4x1 --height 170
  local i=7; for n in starfish scallop whelk urchin glass; do $P sprites $r/life/out.png $o/$n.png 4x3 --only $((i++)) --cols 1 --height 180; done
  $P sprites $r/fish/out.png $o/goby.png 4x2 --only 0,1,2,3 --cols 4 --middle --despill --height 110
  $P sprites $r/fish/out.png $o/blenny.png 4x2 --only 4,5,6,7 --cols 4 --middle --despill --height 110
  living tide-pool
}

toy-shelf() {
  local r=art/raw/toy-shelf o=content/images/toy-shelf
  icons toy-shelf; $P icons $r/fix/out.png content/iconpacks/toy-shelf code 1
  $P photo $r/bg/out.png $o/shelf.jpg 2560x1440
  $P sprites $r/robot/out.png $o/robot.png 4x3 --only 0,1,2,3,4,5,6,7 --cols 4 --height 330
  $P sprites $r/robot/out.png $o/jack.png 4x3 --only 8,9,10,11 --cols 4 --height 350
  for n in mouse:0 rocket:2 ball:4 star:5 top:6 heart:8; do $P sprites $r/toys/out.png $o/${n%:*}.png 3x3 --only ${n#*:} --cols 1; done
  living toy-shelf
}

grand-hotel() {
  local r=art/raw/grand-hotel o=content/images/grand-hotel
  icons grand-hotel; $P icons $r/fix/out.png content/iconpacks/grand-hotel code 1
  for n in bg:lobby desk:desk lift:lift; do $P photo $r/${n%:*}/out.png $o/${n#*:}.jpg 2560x1440 --neutral 0.5; done
  $P sprites $r/staff/out.png $o/page.png 4x1 --height 560
  local i=0; for n in trolley gramophone palm armchair papers bell telephone lilies dachshund; do $P sprites $r/things/out.png $o/$n.png 3x3 --only $((i++)) --cols 1; done
  rm $o/trolley.png; living grand-hotel
}

slow-train() {
  local r=art/raw/slow-train o=content/images/slow-train
  icons slow-train
  living slow-train
  $P strip $r/sky/out.png $o/sky.jpg --opaque --width 1920
  $P strip $r/hills/out.png $o/hills.png --width 1920 --despill
  $P strip $r/fields/out.png $o/fields.png --width 1920 --despill
  $P strip $r/near/out.png $o/near.png --width 1920 --despill
  local i=0; for n in pole signal cows station oak bridge; do $P sprites $r/passing/out.png $o/$n.png 3x2 --only $((i++)) --cols 1 --despill; done
}

rooftop-rain() {
  local r=art/raw/rooftop-rain o=content/images/rooftop-rain
  icons rooftop-rain
  $P photo $r/dry/out.png $o/roof.jpg 2560x1440
  $P sprites $r/cat/out.png $o/cat.png 4x2 --only 0,1,2,3 --cols 4 --top --height 330
  $P sprites $r/cat/out.png $o/pigeon.png 4x2 --only 5,6 --cols 2 --height 150
  $P sprites $r/cat/out.png $o/lantern.png 4x2 --only 7 --cols 1 --height 260
  $P cut $r/train/out.png $o/train.png --height 120
  living rooftop-rain; rm $o/lantern.png
}

for world in "${@:-pocket-harbour tide-pool toy-shelf grand-hotel slow-train rooftop-rain}"; do for w in $world; do if declare -F -- "$w" >/dev/null; then "$w"; else windows_icons "$w"; fi; done; done

#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
PYTHON="$(scripts/fleet/python.sh 2>/dev/null || command -v python3 || command -v python)"
P() { "$PYTHON" scripts/qa/play.py do "$@"; }
mkdir -p tmp/qa
P '/time set 6000' '/weather clear' '/gamerule doDaylightCycle false' '/gamerule doMobSpawning false' '/kill @e[type=!player]' '/fill 0 150 0 24 150 14 minecraft:smooth_stone' '/tp @s 9 153 11 180 32' >/dev/null
x=0
for b in ore_ruby ore_green_sapphire ore_sapphire ore_silver ore_tin ore_tungsten ore_nikolite rubber_leaves; do
  P "/setblock $((x+2)) 151 1 rustpower_2:$b" >/dev/null
  x=$((x+2))
done
P '/setblock 2 150 3 minecraft:grass_block' '/setblock 2 151 3 rustpower_2:indigo_flower' '/setblock 4 150 3 minecraft:grass_block' '/setblock 4 151 3 rustpower_2:rubber_sapling' \
 '/setblock 6 151 3 rustpower_2:solar_panel' '/setblock 8 151 3 rustpower_2:transformer[facing=down]' '/setblock 10 151 3 rustpower_2:backplane' '/setblock 12 151 3 rustpower_2:ram_module' '/setblock 14 151 3 rustpower_2:grate[facing=up]' '/setblock 16 151 3 rustpower_2:grate[facing=south]' \
 '/setblock 3 151 6 rustpower_2:grate[facing=east]' '/setblock 4 151 6 rustpower_2:pipe' '/setblock 5 151 6 rustpower_2:pipe' '/setblock 6 151 6 rustpower_2:pump[facing=west]' '/setblock 7 151 6 rustpower_2:pipe' '/setblock 8 151 6 rustpower_2:pipe' '/setblock 8 152 6 rustpower_2:pipe' '/setblock 9 151 6 rustpower_2:pipe' \
 '/setblock 11 151 6 rustpower_2:pneumatic_tube' '/setblock 12 151 6 rustpower_2:accelerator[facing=west]' '/setblock 13 151 6 rustpower_2:magtube' '/setblock 15 151 6 rustpower_2:accelerator[facing=up]' '/setblock 17 151 6 rustpower_2:pump[facing=south]' | cut -c1-160 | grep -v 'Changed' || true
P '~40' '/data get block 5 151 6' '/data get block 8 151 6' '/data get block 6 151 6' "screenshot $PWD/tmp/qa/s1.png" | cut -c1-300

#!/bin/zsh
# gates.sh OUT.png: every kind of gate in a row of the running probe game, seen from above.
G=(not_gate and_gate nor_gate rs_latch toggle_latch repeater timer counter sequencer state_cell randomizer light_sensor pulse_former synchronizer multiplexer)
c=('/gamemode creative' '/time set noon' '/tp @s 0 105 -6 0 40' '~40' '/fill -12 99 -12 12 99 12 stone' '/fill -12 100 -2 24 104 12 air'); i=0
for g in $G; do x=$((3-(i%5)*2)); z=$((i/5*2)); c+=("/setblock $x 100 $z redpower_2:${g}[facing=north]"); i=$((i+1)); done
c+=('/setblock 3 100 -1 redstone_block' '/setblock -5 100 0 redpower_2:wire_blutricity' '/setblock -6 100 0 redpower_2:wire_blutricity' '/setblock -6 100 1 redpower_2:wire_blutricity_insulated' '/setblock -5 100 3 redpower_2:ribbon_cable' '/gamemode spectator' '/tp @s -1 104 -1.5 0 60' '~220' "screenshot $1")
python3.13 tmp/qa/play.py do $c 2>&1 | tail -1 | cut -c1-200

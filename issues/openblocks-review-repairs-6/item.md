---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: repairs after the sixth review (paint can's sides, five icons, the glider in the hand)

## Description

## Comments

### 2026-12-31T11:15:50Z · @domain-builder-pro

[domain-builder-pro] done: All points of the sixth review are in: the paint can shows its handle side to the player, six icons and the held glider are as in the original. Last build native-data-bf1fb49c08cb, final runs without failure; contract-check waits for a correction of paintcan.json.
Files: mods/openblocks/content/assets/openblocks/blockstates/paintcan.json, mods/openblocks/content/assets/openblocks/items/paintcan.json, mods/openblocks/content/assets/openblocks/items/bear_trap.json, mods/openblocks/content/assets/openblocks/items/xpshower.json, mods/openblocks/content/assets/openblocks/models/block/paintcan.json, mods/openblocks/content/assets/openblocks/models/block/paintcan_north.json, mods/openblocks/content/assets/openblocks/models/block/paintcan_east.json, mods/openblocks/content/assets/openblocks/models/block/paintcan_south.json, mods/openblocks/content/assets/openblocks/models/block/paintcan_west.json, mods/openblocks/content/assets/openblocks/models/item/paintcan.json, mods/openblocks/content/assets/openblocks/models/item/bear_trap.json, mods/openblocks/content/assets/openblocks/models/item/xpshower.json, mods/openblocks/content/assets/openblocks/models/item/cannon.json, mods/openblocks/content/assets/openblocks/models/item/grave.json, mods/openblocks/content/assets/openblocks/models/item/hangglider.json, mods/openblocks/content/assets/openblocks/models/item/luggage.json, mods/openblocks/content/assets/openblocks/models/item/luggage_special.json, mods/openblocks/content/assets/openblocks/models/item/projector.json, mods/openblocks/hooks/src/glider/hand.rs, planning/mods/openblocks.contract/zz_fix6.json
STATUS: done.
FILES: see files. Only models and one comment (hand.rs); no behaviour in code changed.
TEST: make agent-gate MOD=openblocks passed. make contract-check MOD=openblocks FAILS with 4 lines, all from the wrong `faces` of paintcan.json (contract), see the first follow_up; it passes only once those are corrected. fs6f drawn 5/5 (the final trials), fs6b drawn 15/15 (older ones with photos), fs6d undrawn 12/12 (paint can, brush, glider), 0 failed. fs6c had one failure: my own measuring spot for the shower, moved since.
OLD STATE: photos in part_fs6before; on the old build 5782c5907a2f the final paint can trial fails on all four sides (fs6old) and the icon trial on luggage, grave and shower (fs6old, fs6old2).
BUILDS: 1 compile (native-050b304-20c5dfabfce0), then a data build without a compile: native-data-bf1fb49c08cb, on which all runs above were played.
1 PAINT CAN, done. Reckoned again: a player looking north gives XP_YP, no turn, so SOUTH, the front, looks at him. BlockDrawingTable has its front on SOUTH and the same two modes; in our game its front looks at the player, so the can's must. All four directions placed by clicks beside a drawing table: both fronts look at the player. The box: BlockPaintCanRenderer is registered without RotatedBlockRenderer and the bounds are fixed, so x 0.25 to 0.7 never turns; only the pictures go round. Hence four models without a turn, as the hit box always was; before, the drawn can turned off its hit box. The sides' u are those of 1.7.10's RenderBlocks (from memory: 4 to 11.2 on the north side too). Icon: front right, left side left. In the hand: third person as before; first person now shows the plain and the left side, as the original's turn of 90 degrees gives.
2 LUGGAGE, done: the lock is on the left face; also 0.8 pixel higher, which Forge's helper gives (the tank's own -0.1 in the slot makes up for the same). In third person it is turned a quarter by the same reckoning.
3 GRAVE, done from ModelGrave's boxes at 180 degrees. 4 XP SHOWER, done, at 180 degrees. 5 BEAR TRAP, done, jaws up by 0.4 rad. 7 CANNON, done, six faces. Each compared with the Java's boxes by script: every face and texel equal. The cannon's change cannot be seen in the slot.
6 HANG GLIDER, done; the reckoning convinced me: ItemRendererPaintCan moves by +0.5 when held, which only makes sense if Forge moves a helped item by -0.5, and the glider's renderer repeats the turn Forge gives an item without the helper. First person: only the tip is seen, low and left of where it was. Third person: it hangs upright before the leg instead of lying flat in the fist.
8 PROJECTOR: all 60 faces equal to ModelProjector's; its icon stood a quarter off by the luggage's reckoning, put right with display.gui (hardly visible: the shape is the same from all four sides). /DEV/NULL and TANK in the hand: right (cube of 0 to 1 in the block's place, the same from all sides); the block inside /dev/null stands as today's game holds it. gui/book.png and gui/components.png are byte for byte those of the OpenModsLib jar (the OpenBlocks jar has none): no difference. entity/villager/profession/radio.png is models/king-ish.png of the OpenBlocks jar; every pixel that differs is one we cleared, all within x 32-63, y 0-17, since today's villager would draw a hat there and the original's had none (note in asset-map.json).
UNPROVEN: the hand and slot places of 1.7.10 and Forge are from memory; nobody has run the original beside ours. The left hand was not photographed (the original has none).
CORE-NEEDS: none.

## Resolution

### 2026-12-31T11:15:50Z · @conductor

All points of the sixth review are in: the paint can shows its handle side to the player, six icons and the held glider are as in the original. Last build native-data-bf1fb49c08cb, final runs without

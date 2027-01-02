---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:crane-draw-carried
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-carried-block']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Crane drawing: the carried block

The carried block drawn as its own block state, an item-style cube at (x, y + 0.5, z) with full brightness and the terrain atlas, not turning with the entity (yaw 0 as made); a half chest is drawn as a single chest (answer 6). Its render hook is render_non_living_pre with the entity's state from the spawn payload (add_payload). Done: levels 1 and 3 of mounted_block's drawing pass; contract-check clean for mounted_block.

Size: ~60k tokens.
Covers: mounted_block
Read first: spec Carried block, Drawing
Java: EntityBlockRenderer#doRender
Files: mods/openblocks/hooks/src/crane/draw_carried.rs

## Comments

### 2026-12-31T02:47:43Z · @domain-builder

[domain-builder] partial: Carried block shown by a block display that is never saved; not yet seen in the game
Files: mods/openblocks/hooks/src/crane/draw_carried.rs, mods/openblocks/hooks/src/crane/carried.rs, mods/openblocks/hooks/src/lib.rs
Interim report, work goes on. TEST: cargo test (crane) 27 passed, make hooks-cargo passed. Run cc3a (build 1) played only 2 look scenarios without any check of a picture; it is no proof. In it both pictures were missing in the atlas, so backpack, arm and magnet were not drawn; the entries are added and build 2 is running.

### 2026-12-31T03:14:52Z · @domain-builder

[domain-builder] partial: A carried block is shown by a block display that is never saved; its undrawn scenario passed in cc3f, its picture scenario failed one step in cc3e and the corrected version is not seen passing.
Files: mods/openblocks/hooks/src/crane/draw_carried.rs, mods/openblocks/hooks/src/crane/carried.rs, mods/openblocks/hooks/src/lib.rs
PASSED in run cc3f (build 3): 'cc3 a carried block shows one picture, gone when it is put down, when the backpack is off and after a relog'. NOT PROVEN: 'cc3 a carried block is seen on the magnet, and nothing of it once it is put down': in cc3e the chest on the magnet and the picture after a relog passed, the step after putting it down failed with 4000 changed pixels. They lie at x 816-1099, y 900-931, where the item name 'Crane Control' was on the screen in the first photo; I cut the region above it and played cc3g, whose result I have NOT read. Its name in zz_crane.json still lacks 'unproven': treat it as unproven. LOOKED AT (cc3b): chest, half a double chest (as a single one), furnace, stairs, sand, leaves in their colour, fence. The picture of carried glass was overwritten by another photo of the same name, so carried GLASS was not looked at. HOW: the engine draws no declared non-living entity on a connected client and has no world draw for chests, so not render_non_living_pre but a minecraft:block_display follows each mounted block, full bright, set_saved false. It works for every carrier of a mounted_block, the golden egg's too; carried::SEEN and carried::tell are gone. DIFFERENCES: killing the display by command makes the block drop itself (seen in run cc3c: the stone was not put down; its drop was not counted); selectors for block_display find it; stairs keep their facing.

### 2026-12-31T03:14:52Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-31T03:54:32Z · @conductor

Committed in be4e01b9b, its light in 5b441875b; compared with EntityBlockRenderer; its scenarios passed in cc3f, cc3g and ffm. Carried glass was not looked at.

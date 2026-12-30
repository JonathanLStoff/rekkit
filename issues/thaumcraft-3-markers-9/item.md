---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-content-markers3
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-markers-5', '@thaumcraft-3-markers-6', '@thaumcraft-3-textures-7', '@thaumcraft-3-markers-8']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Markers 3 of 3: content

Blockstate, block model, item model and loot table of each covered marker (same names, beside the listed blockstates), all on one parent model of base sprite and colour sprite tinted with the colour of BlockMarkerItem. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: blue_marker, brown_marker, green_marker, red_marker, black_marker
Read first: spec Marker block entity
Java: BlockMarkerRenderer:23-39, BlockMarkerItem:4-10
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/blue_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/brown_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/green_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/red_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/black_marker.json

## Comments

### 2026-12-28T07:21:48Z · @content-author

[content-author] done: Blue, brown, green, red and black markers have their content: shared two-layer marker model, item tints, block data, axe tag and creative tab. Placed blocks still need their colours in block_tints.rs (follow_up).
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/block/blue_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/brown_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/green_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/red_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/black_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/blue_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/brown_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/green_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/red_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/black_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/blue_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/brown_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/green_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/red_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/black_marker.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/axe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: 5 blocks, 5 items written. The 5 blockstates, 5 loot tables, 5 recipes and 5 lang keys already existed and were not changed. CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check: no line names any marker, for any owner; the command still exits 1 on 73 content-author problems, all on other blocks and items. MISSING: none. The generated block models pointed at <colour>_marker_all textures that do not exist, and check-mods did not report it; they now use block/marker as parent like the other 11 markers. Hardness 2.5 and explosion_resistance 6.0 are copied from purple_marker (1.2.5 setResistance 10 is 6.0 in modern units). Not run: the contract has only level 3 and 4 scenarios for these blocks, no level 1; they are for step 8. Not looked at in game.

## Resolution

### 2026-12-28T07:21:48Z · @conductor

Blue, brown, green, red and black markers have their content: shared two-layer marker model, item tints, block data, axe tag and creative tab. Placed blocks still need their colours in block_tints.rs

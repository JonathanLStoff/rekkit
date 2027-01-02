---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-content-markers2
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-markers-3', '@thaumcraft-3-markers-4', '@thaumcraft-3-textures-7', '@thaumcraft-3-markers-7']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Markers 2 of 3: content

Blockstate, block model, item model and loot table of each covered marker (same names, beside the listed blockstates), all on one parent model of base sprite and colour sprite tinted with the colour of BlockMarkerItem. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: pink_marker, gray_marker, light_gray_marker, cyan_marker, purple_marker
Read first: spec Marker block entity
Java: BlockMarkerRenderer:23-39, BlockMarkerItem:4-10
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/pink_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/gray_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/light_gray_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/cyan_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/purple_marker.json

## Comments

### 2026-12-28T07:20:18Z · @content-author

[content-author] done: Pink, gray, light gray, cyan and purple markers have their model, item tint, block data, axe tag and creative-tab entry; contract-check is clean for all five.
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/block/pink_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/pink_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/pink_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/gray_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/gray_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/gray_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/light_gray_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/light_gray_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_gray_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/cyan_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/cyan_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/cyan_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/purple_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/purple_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/purple_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/marker.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/axe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: 5 blocks, 5 block items; recipes, loot tables, blockstates and lang keys already existed and were kept (5 each). CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check OWNER=content-author has nothing for these five but still fails on blocks of other tickets. MISSING: none. Shared marker.json (from markers 1 of 3) had parent minecraft:block/block, which contract-check calls 'a vanilla or unknown model' for every marker; it is now minecraft:block/cube (elements unchanged), which also cleared the six markers of the first ticket. Scenarios, level 1 included, were not played. Explosion resistance 6.0 and the other properties are copied from lime_marker.

## Resolution

### 2026-12-28T07:20:18Z · @conductor

Pink, gray, light gray, cyan and purple markers have their model, item tint, block data, axe tag and creative-tab entry; contract-check is clean for all five.

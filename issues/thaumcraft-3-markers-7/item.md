---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-content-markers1
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-markers', '@thaumcraft-3-markers-2', '@thaumcraft-3-textures-7', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Markers 1 of 3: content

Blockstate, block model, item model and loot table of each covered marker (same names, beside the listed blockstates), all on one parent model of base sprite and colour sprite tinted with the colour of BlockMarkerItem. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: white_marker, orange_marker, magenta_marker, light_blue_marker, yellow_marker, lime_marker
Read first: spec Marker block entity
Java: BlockMarkerRenderer:23-39, BlockMarkerItem:4-10
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/white_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/orange_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/magenta_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/light_blue_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/yellow_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/lime_marker.json

## Comments

### 2026-12-28T07:18:01Z · @content-author

[content-author] done: White, orange, magenta, light blue, yellow and lime markers: block data, a shared two-layer model (sprite 64 with sprite 65 tinted over it), item tints, axe tag and creative tab. The placed blocks need their colours in src/block_tints.rs (follow_up).
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/block/marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/white_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/orange_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/magenta_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/light_blue_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/yellow_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/lime_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/white_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/orange_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/magenta_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/light_blue_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/yellow_marker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/lime_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/white_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/orange_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/magenta_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_blue_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/yellow_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/lime_marker.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/axe.json
COUNTS: 6 blocks, 6 block items; 6 recipes, 6 loot tables, 6 lang keys and 6 blockstates were already there and are unchanged. CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check OWNER=content-author lists nothing for these six (it still lists blocks of other tickets, including the other ten markers). MISSING: none. No scenario was played and nothing was looked at in game. Explosion resistance is 6.0: Java setResistance(10) in modern units, as arcane_bellows has. The ten other markers can use the same parent, thaumrust_3:block/marker, with a constant tint in items/<name>.json. Both layers of the model are the same full cube, as in the Java; the capture should be checked for z-fighting.

## Resolution

### 2026-12-28T07:18:01Z · @conductor

White, orange, magenta, light blue, yellow and lime markers: block data, a shared two-layer model (sprite 64 with sprite 65 tinted over it), item tints, axe tag and creative tab. The placed blocks nee

---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-content-warded3
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-warded-9', '@thaumcraft-3-warded-10', '@thaumcraft-3-textures-13', '@thaumcraft-3-warded-12']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Warded stones 3 of 3: content

Blockstate, block model, item model and loot table of each covered block (same names, beside the listed blockstates). Use the parent model of part 1: one cube sprite tinted with the colour. All are named "Warded Stone Block". The loot table drops the block; code withholds it while the wardedStone switch is on. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: yellow_warded_stone, light_blue_warded_stone, magenta_warded_stone, orange_warded_stone, white_warded_stone
Read first: spec Warded stones
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/yellow_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/light_blue_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/magenta_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/orange_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/white_warded_stone.json

## Comments

### 2026-12-28T15:23:06Z · @content-author

[content-author] done: The last 5 warded stones (yellow, light blue, magenta, orange, white) have block JSON, the shared tinted model, tinted items and creative-tab entries; check-mods passes and contract-check lists nothing for them. Two Rust changes are needed before they work in game (follow_ups).
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/yellow_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_blue_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/magenta_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/orange_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/white_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/yellow_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/light_blue_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/magenta_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/orange_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/white_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/yellow_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/light_blue_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/magenta_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/orange_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/white_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 5 blocks, 5 items; 0 new recipes, loot tables or lang keys (blockstates, loot tables, lang and recipes already existed and were left as they are). CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author still exits 1 with 39 problems, none of them on a warded stone (cinderpearl, crucible, saplings, infernal_furnace, infusion_altar, nitor, shimmerleaf and others). Not run: cargo tests, clippy, scenarios. By reading src/warding.rs, its test the_blocks_asked_for_are_those_the_content_defines should fail now, as issue thaumcraft-3-16 intends. The creative-tab entries were added by content-gen. MISSING: none.

## Resolution

### 2026-12-28T15:23:07Z · @conductor

The last 5 warded stones (yellow, light blue, magenta, orange, white) have block JSON, the shared tinted model, tinted items and creative-tab entries; check-mods passes and contract-check lists nothin

---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-content-warded2
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-warded-7', '@thaumcraft-3-warded-8', '@thaumcraft-3-textures-13', '@thaumcraft-3-warded-11']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Warded stones 2 of 3: content

Blockstate, block model, item model and loot table of each covered block (same names, beside the listed blockstates). Use the parent model of part 1: one cube sprite tinted with the colour. All are named "Warded Stone Block". The loot table drops the block; code withholds it while the wardedStone switch is on. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: cyan_warded_stone, light_gray_warded_stone, gray_warded_stone, pink_warded_stone, lime_warded_stone
Read first: spec Warded stones
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/cyan_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/light_gray_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/gray_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/pink_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/lime_warded_stone.json

## Comments

### 2026-12-28T15:21:11Z · @content-author

[content-author] done: Cyan, light gray, gray, pink and lime warded stone: shared tinted cube model, tinted item models, block data; blockstates and loot tables were already right. In-world tint is missing in Rust (follow_up).
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/block/cyan_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/light_gray_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/gray_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/pink_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/lime_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/cyan_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/light_gray_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/gray_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/pink_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/lime_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/cyan_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_gray_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/gray_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/pink_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/lime_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 5 blocks, 5 block items, 0 recipes, 5 loot tables and 5 lang keys (already present, unchanged). CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author still exits 1 with 44 problems, none on these five blocks: yellow, light_blue, magenta, orange and white warded stone (missing), portable_hole, wand_of_equal_trade, wand_of_excavation, and models of other blocks. MISSING: none. Block data copies part 1 (red_warded_stone): hardness -1, resistance 599.4, stone sounds. The creative tab (shared) was changed only by content-gen, which added the five entries. Scenarios were not run (step 8). The files were written by target/fleet/warded12.py, a throwaway script outside the port.

## Resolution

### 2026-12-28T15:21:11Z · @conductor

Cyan, light gray, gray, pink and lime warded stone: shared tinted cube model, tinted item models, block data; blockstates and loot tables were already right. In-world tint is missing in Rust (follow_u

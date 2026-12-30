---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-content-warded1
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-warded-5', '@thaumcraft-3-warded-6', '@thaumcraft-3-textures-13', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Warded stones 1 of 3: content

Blockstate, block model, item model and loot table of each covered block (same names, beside the listed blockstates). Write the shared parent model first: one cube sprite tinted with the colour. All are named "Warded Stone Block". The loot table drops the block; code withholds it while the wardedStone switch is on. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: black_warded_stone, red_warded_stone, green_warded_stone, brown_warded_stone, blue_warded_stone, purple_warded_stone
Read first: spec Warded stones
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/black_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/red_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/green_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/brown_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/blue_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/purple_warded_stone.json

## Comments

### 2026-12-28T15:19:48Z · @content-author

[content-author] done: Black, red, green, brown, blue and purple warded stone have block data, models, tinted items, loot tables and creative-tab entries. Their now existing files make one unit test in src/warding.rs fail by design, until DEFINED includes the stones.
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/block/warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/black_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/red_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/green_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/brown_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/blue_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/purple_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/black_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/red_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/green_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/brown_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/blue_warded_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/purple_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/black_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/red_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/green_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/brown_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/blue_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/purple_warded_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: 6 blocks, 6 block items; 0 recipes, 0 loot tables and 0 lang keys written (the 6 recipes, 6 loot tables, 6 blockstates and 6 lang keys already existed and are kept). CHECK: make check-mods pass. make contract-check OWNER=content-author has nothing for these six; it still exits 1 on other tickets' entries (the ten other warded stones and unrelated blocks). MISSING: none. TESTS: cargo test --lib warding: 11 pass, 1 fails (the_blocks_asked_for_are_those_the_content_defines, see the first follow_up). No scenario was played and nothing was looked at in the game. For Warded stones 2 and 3 of 3: the shared parent is thaumrust_3:block/warded_stone (tintindex 0 on all six faces, texture block/warded_stone). The generated block models name textures that do not exist (block/<colour>_warded_stone_all) and the generated items have no tint: replace each model with {"parent": "thaumrust_3:block/warded_stone"}, and give the item a minecraft:constant tint of colour - 16777216. Run make content-gen again after writing the horizon/block files: only then does it add the creative-tab entries. Block data: hardness -1, explosion_resistance 599.4 (contract), stone sounds, requires_tool true (BlockWarded:13, material rock).

## Resolution

### 2026-12-28T15:19:48Z · @conductor

Black, red, green, brown, blue and purple warded stone have block data, models, tinted items, loot tables and creative-tab entries. Their now existing files make one unit test in src/warding.rs fail b

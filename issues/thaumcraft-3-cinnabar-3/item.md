---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-content-minerals
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-cinnabar', '@thaumcraft-3-cinnabar-2', '@thaumcraft-3-textures-9', '@thaumcraft-3-textures-12', '@thaumcraft-3-textures-13', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Cinnabar, amber, tile and arcane wood: content

Blockstate, block model, item model and loot table of each covered block (same names, beside the listed blockstates). Plain cubes; the amber blocks see-through. The two ores need an iron pickaxe; arcane wood is in the beacon base tag. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: cinnabar_ore, amber_bearing_stone, amber_block, amber_bricks, obsidian_tile, arcane_wood_block
Read first: spec Cinnabar Ore and Amber Bearing Stone, Amber Block and Amber Bricks, Obsidian Totem and Obsidian Tile, Arcane Wood Block
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/cinnabar_ore.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/amber_bearing_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/amber_block.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/amber_bricks.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/obsidian_tile.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_wood_block.json

## Comments

### 2026-12-28T07:45:39Z · @content-author

[content-author] done: Content for cinnabar ore, amber bearing stone, amber block and bricks, obsidian tile and arcane wood block is written; check-mods passes and contract-check lists none of the six. Not played in game.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/cinnabar_ore.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/amber_bearing_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/amber_block.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/amber_bricks.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/obsidian_tile.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_wood_block.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/amber_bearing_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/cinnabar_ore.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/amber_bearing_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/amber_block.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/amber_bricks.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_wood_block.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/axe.json, mods/thaumrust_3/content/data/minecraft/tags/block/beacon_base_blocks.json, mods/thaumrust_3/content/data/minecraft/tags/block/needs_iron_tool.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: 6 blocks, 0 items, 0 recipes, 1 loot table written by hand (5 generated ones kept), 0 new lang keys (6 already there), 6 creative-tab entries. CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author: 67 problems remain in the mod, none for these six blocks. MISSING: none. Scenarios were not run. Explosion resistance: the Java's b(5) and b(10) are written as 3 and 6 (x3/5, as arcane_stone_block does); obsidian_tile overrides getExplosionResistance, so 999 is used directly. No harvest level is set in BlockCosmeticSolid or BlockCosmeticOpaque, so any pickaxe gets those drops. Model edit by hand: the generated models of five blocks named <name>_all textures that do not exist (the files are <name>.png), so I pointed them at the existing files; `make content-gen ARGS=--force` would undo that. obsidian_tile keeps obsidian_tile_all, which exists. Amber blocks use the minecraft:glass template and their textures have alpha 219-234; that they are drawn see-through is not confirmed in game.

## Resolution

### 2026-12-28T07:45:39Z · @conductor

Content for cinnabar ore, amber bearing stone, amber block and bricks, obsidian tile and arcane wood block is written; check-mods passes and contract-check lists none of the six. Not played in game.

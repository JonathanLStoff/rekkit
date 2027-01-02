---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:blocks-content-cage
- mod:oxidized_shards
- role:content-author
- step:3
- ticket
blocked_by: ['@soul-shards-contracts', '@soul-shards-contracts-4', '@soul-shards-scaffold', '@soul-shards-spawned']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul cage: block, model, loot, pickaxe tag

soul_cage by the table of 'Block properties': a full cube on minecraft:stone with occludes false, requires_tool, one variant, cube_all with textures/block/soul_cage.png as a cutout, item model the block model. Loot: itself, survives_explosion, nothing more (the shard of a filled cage is code). The tag file lists all three blocks, without replace. The name is already in en_us.json. No recipe (items part). The texture comes with blocks-textures. Done: check-mods is clean but for the texture; the cage can be placed and drops itself to a pickaxe only.

Size: ~60k tokens.
Covers: soul_cage
Read first: spec Block properties, Block faces
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/block/soul_cage.json, mods/oxidized_shards/content/assets/oxidized_shards/blockstates/soul_cage.json, mods/oxidized_shards/content/assets/oxidized_shards/models/block/soul_cage.json, mods/oxidized_shards/content/assets/oxidized_shards/items/soul_cage.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/blocks/soul_cage.json, mods/oxidized_shards/content/data/minecraft/tags/block/mineable/pickaxe.json

## Comments

### 2026-12-28T17:15:18Z · @content-author

[content-author] done: soul_cage content written (block data, cutout cube_all model, blockstate, item model, loot, creative tab, pickaxe tag); check-mods passes. contract-check still fails for the cage on the sprite-sheet lookup only, and placing/dropping was not run in game.
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/block/soul_cage.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/creative_tab/oxidized_shards.json, mods/oxidized_shards/content/data/oxidized_shards/loot_table/blocks/soul_cage.json, mods/oxidized_shards/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/oxidized_shards/content/assets/oxidized_shards/blockstates/soul_cage.json, mods/oxidized_shards/content/assets/oxidized_shards/models/block/soul_cage.json, mods/oxidized_shards/content/assets/oxidized_shards/items/soul_cage.json
COUNTS: 1 block, 0 items, 0 recipes, 1 loot table, 0 new lang keys (block.oxidized_shards.soul_cage was already there). CHECK: make check-mods MOD=oxidized_shards pass. contract-check OWNER=content-author: FAILS, 25 problems in the mod, 6 of them soul_cage (one per face: 'no soulshards-b.png in the archives of asset-map.json'); the other 19 are the forge, the crystal and items, outside this ticket. NOT VERIFIED: placing the cage and its pickaxe-only drop; no scenario was run, the data only follows the spec table. MODEL: content-gen wrote a six-face minecraft:block/cube without a render type; I replaced it by hand with cube_all plus render_type minecraft:cutout (as applied_energistics' models do), as the ticket asks. How the cutout looks is unseen, since the texture does not exist yet. MISSING: textures/block/soul_cage.png (blocks-textures); check-mods does not report its absence.

## Resolution

### 2026-12-28T17:15:19Z · @conductor

soul_cage content written (block data, cutout cube_all model, blockstate, item model, loot, creative tab, pickaxe tag); check-mods passes. contract-check still fails for the cage on the sprite-sheet l

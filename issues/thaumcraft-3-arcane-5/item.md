---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-content-bore
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane', '@thaumcraft-3-arcane-2', '@thaumcraft-3-textures', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Arcane bore and base: content

Blocks, resting models from Bore.png (the head turns by the renderer), item models and loot tables. The bore faces any of six ways and stands above or under its base; the base faces four. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. No recipes here: the o3-recipes-* tickets write them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: arcane_bore, arcane_bore_base
Read first: spec Arcane Bore block entity, Arcane Bore Base block entity
Java: BlockWoodenDevice:153-183, BlockWoodenDevice:185-211
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_bore.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bore.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/arcane_bore.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_bore_base.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bore_base.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/arcane_bore_base.json

## Comments

### 2026-12-28T04:49:12Z · @content-author

[content-author] done: Arcane bore and bore base: block data, blockstates and models baked from ModelBore/ModelBoreBase. check-mods passes; contract-check still lists 12 face lines for them, all because asset-map.json names no archive. Not yet seen in game.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_bore.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_bore_base.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_bore.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_bore_base.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bore.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bore_side.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bore_down.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bore_hung.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bore_side_hung.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bore_down_hung.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bore_base.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bore_base_east.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bore_base_south.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bore_base_west.json
COUNTS: 2 blocks, 2 block items, 0 recipes (o3-recipes-* tickets), 2 loot tables and 2 lang keys (already there, unchanged). CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author is NOT clean: 12 lines for these blocks, 'no thaumcraft/resources/Bore.png in the archives of asset-map.json' (6 faces each), so the faces have not been compared with the original; no shape, facing or model line is left. The other lines listed for the mod are other tickets' blocks. No scenario was played, and neither the models nor the 2-block shape was looked at in game. DATA: template minecraft:glass (does not occlude); hardness 2.5, explosion resistance 6 (Java b(10.0F) x3/5), wood sounds, no tool needed (BlockWoodenDevice:19-22; the wood sound is my reading of the obfuscated 'e'). STATES: base facing (4, default north); bore facing (6, default up as TileArcaneBore:57), plus two booleans I added, default false: hung (base above, plate drawn on top, TileArcaneBoreRenderer:20) and wand (outline and collision one block longer the way it faces, BlockWoodenDevice:163-177). Native code must set both. MODELS: textures/block/bore.png, box UVs from the Java. The spinning emitter, vortex and jar core are not in them: they are the renderer's. content-gen added both blocks to the creative tab. MISSING: none.

## Resolution

### 2026-12-28T04:49:12Z · @conductor

Arcane bore and bore base: block data, blockstates and models baked from ModelBore/ModelBoreBase. check-mods passes; contract-check still lists 12 face lines for them, all because asset-map.json names

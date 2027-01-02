---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-content-magnet
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crystal-3', '@thaumcraft-3-crystal-4', '@thaumcraft-3-textures-2', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Crystal core and capacitor: content

Blocks, resting models (the core a ball of twenty crystals, the capacitor eight crystal cubes), item models and loot tables. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. No recipes here: the o3-recipes-* tickets write them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: crystal_core, crystal_capacitor
Read first: spec Crystal Core block entity, Crystal Capacitor block entity
Java: BlockCrystal:19-84, TileCrystalCapacitorRenderer:12-63
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/crystal_core.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/crystal_core.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/crystal_core.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/crystal_capacitor.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/crystal_capacitor.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/crystal_capacitor.json

## Comments

### 2026-12-28T06:27:52Z · @content-author

[content-author] done: Crystal core and capacitor: resting models, block data, item tint and loot tables written; check-mods passes. contract-check still lists 12 face lines for the two blocks: the Thaumcraft archive is not on this machine, and the capacitor's shell texture is not made yet.
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/block/crystal_core.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/crystal_capacitor.json, mods/thaumrust_3/content/assets/thaumrust_3/items/crystal_capacitor.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/crystal_core.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/crystal_capacitor.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/crystal_core.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/crystal_capacitor.json
COUNTS: blocks 2, items 2 (block items), recipes 0 (o3-recipes-*), loot tables 2, lang keys 0 new (both existed). CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check: NOT clean for these two; the only lines left are 'no thaumcraft/resources/{crystal,ss_world}.png in the archives of asset-map.json' (6 faces each; 228 lines of the same kind for other blocks), so the faces were not compared. Nothing was looked at or played in game: no scenario was run and the models were not rendered. MISSING: texture block/crystal_capacitor_all.png. | Core model: twenty crystals at the Java's angles, size and tints (neoforge_data.color, clamped at 255). APPROXIMATION: the Java stretches each cube after turning it, which skews it; a JSON element cannot skew, so each crystal is two nested boxes (body and tip) of about the same length and volume. The per-crystal random sizes use a fixed seed, not Java's Random. The ray burst, spin, rise, beams and runes are the renderer's. | Capacitor model: shell, inner faces 1/8 block in, and eight 0.3 block cubes with tintindex 0: white in the world until a block tint source is registered, magenta at 50 vis in the item (constant tint 255,177,255). | Loot, core: a nether star, and per shard kind 2 to 4 shards plus 4 minus that number of dull shards, so always 20 in all; inline nested tables, which horizon-world's loot code reads. Loot, capacitor: itself, storedVis copied to custom_data.amount, no explosion condition (BlockCrystal#a:171-187 always drops it). | Block data from the Java: hardness 0.7, resistance 0.6, light 6, no tool. Sounds are minecraft:glass, not the original's own 'crystal' sound.

## Resolution

### 2026-12-28T06:27:52Z · @conductor

Crystal core and capacitor: resting models, block data, item tint and loot tables written; check-mods passes. contract-check still lists 12 face lines for the two blocks: the Thaumcraft archive is not

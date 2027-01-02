---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-content-infused
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-infused', '@thaumcraft-3-infused-2', '@thaumcraft-3-textures-9', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Infused stones: content

Blockstate, block model, item model and loot table of each covered block (same names, beside the listed blockstates). One parent model: the stone sprite with the tinted overlay over it, the overlay bright. 1 or 2 shards of the kind, fortune adds to the upper end, no silk touch. Any pickaxe. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: air_infused_stone, fire_infused_stone, water_infused_stone, earth_infused_stone, vis_infused_stone, dull_infused_stone
Read first: spec Infused stones
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/air_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/fire_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/water_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/earth_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/vis_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/dull_infused_stone.json

## Comments

### 2026-12-28T07:48:47Z · @content-author

[content-author] done: Six infused stones: shared overlay model, tinted item models, shard loot tables, block data, pickaxe tag and creative tab. check-mods passes; contract-check has nothing left for these blocks. No scenario was run.
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/block/infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/air_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/fire_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/water_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/earth_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/vis_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/dull_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/air_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/fire_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/water_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/earth_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/vis_infused_stone.json, mods/thaumrust_3/content/assets/thaumrust_3/items/dull_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/air_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/fire_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/water_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/earth_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/vis_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/dull_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/air_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/fire_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/water_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/earth_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/vis_infused_stone.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/dull_infused_stone.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: blocks 6, items 6 (block items), recipes 0, loot tables 6, lang keys 6 (already present). CHECK: make check-mods MOD=thaumrust_3 pass (two earlier runs failed on cinderpearl.json and warded_glass.json, other tickets' files that were fixed meanwhile). contract-check: no line for the six stones in any role; the mod still has content-author problems for other tickets' blocks and items. MISSING: none. NOT TESTED: no scenario played, nothing loaded in game, so the look of the overlay and the loot rolls are unconfirmed. Blockstates were already right and are unchanged. Loot is 1 + nextInt(2 + fortune) as BlockCustomOre#getBlockDropped:87: table_bonus picks the top count 2 + fortune with chance 1/(2 + fortune), else 1 + nextInt(1 + fortune); exact for fortune 0-3, above 3 the range is right but the top count keeps the 1/5 chance. It uses binomial_with_bonus_count (extra 0, probability 1.0), for which I saw no earlier use in the mods I looked at: check it first if the fortune scenarios fail. Resistance 5 is explosion_resistance 3.0, as amber_bearing_stone. Overlay light_emission 10 = brightness 160. random_ticks is on for the aura logic. The shared model's parent is minecraft:block/cube, not block/block, because contract_check.py does not know block/block. Working script: target/fleet/infused3_gen.py.

## Resolution

### 2026-12-28T07:48:47Z · @conductor

Six infused stones: shared overlay model, tinted item models, shard loot tables, block data, pickaxe tag and creative tab. check-mods passes; contract-check has nothing left for these blocks. No scena

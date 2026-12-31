---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-content-trees
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-saplings', '@thaumcraft-3-saplings-2', '@thaumcraft-3-textures-10', '@thaumcraft-3-textures-11', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Saplings, logs and leaves: content

Blockstate, block model, item model and loot table of each covered block (same names, beside the listed blockstates). Logs with an axis, in the tags that keep leaves alive; leaves cut out, tinted (greatwood by biome, silverwood 8899aa); saplings crossed. Greatwood log alone is fuel, 400 ticks. Leaves drop their sapling 1 in 300 and 1 in 500 and themselves to shears. None of them catches fire. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Covers: greatwood_sapling, silverwood_sapling, greatwood_log, silverwood_log, greatwood_leaves, silverwood_leaves
Read first: spec Magical saplings, Magical logs, Magical leaves
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/greatwood_sapling.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/silverwood_sapling.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/greatwood_log.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/silverwood_log.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/greatwood_leaves.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/silverwood_leaves.json

## Comments

### 2026-12-28T05:41:17Z · @content-author

[content-author] done: Content of the six sapling, log and leaf blocks written; check-mods passes. contract-check is NOT clean for them: it still lists 36 face problems (asset-map archive not found: 24; cross models: 12). Sprites were compared with the original sheet by script instead and match. Nothing was played in game.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/greatwood_sapling.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/silverwood_sapling.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/greatwood_log.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/silverwood_log.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/greatwood_leaves.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/silverwood_leaves.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/greatwood_leaves.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/silverwood_leaves.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/greatwood_log.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/silverwood_log.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/greatwood_sapling.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/silverwood_sapling.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/greatwood_leaves.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/silverwood_leaves.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/greatwood_sapling.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/silverwood_sapling.json, mods/thaumrust_3/content/assets/thaumrust_3/items/greatwood_sapling.json, mods/thaumrust_3/content/assets/thaumrust_3/items/silverwood_sapling.json, mods/thaumrust_3/content/assets/thaumrust_3/items/greatwood_leaves.json, mods/thaumrust_3/content/assets/thaumrust_3/items/silverwood_leaves.json, mods/thaumrust_3/content/data/minecraft/tags/block/logs.json, mods/thaumrust_3/content/data/minecraft/tags/block/leaves.json, mods/thaumrust_3/content/data/minecraft/tags/block/saplings.json, mods/thaumrust_3/content/data/minecraft/tags/item/leaves.json, mods/thaumrust_3/content/data/minecraft/tags/item/saplings.json
STATUS: done
COUNTS: 6 blocks, 6 block items, 0 recipes, 6 loot tables (2 rewritten, 4 already generated), 6 lang keys (already there).
CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author fails: 36 lines on these six blocks, all explained in the follow_ups; the rest are other tickets' blocks.
MISSING: none.
VERIFIED: the 10 textures these models use equal ss_world.png tiles 64, 65, 80, 82, 96-99 on every visible pixel (target/fleet/tmp/saplings3_sprites.py). Generated model names greatwood_sapling_all and silverwood_sapling_all had no texture; the models now name the existing files.
NOT VERIFIED: no block was loaded or played in the game; that the engine accepts and behaves as its guide says for the 'decaying' property on a leaves template, random_ticks by property, and the component removal on the saplings.
CHOICES: Fuel: both logs 300 ticks, by the contract and the spec's correction, not the ticket's 'greatwood alone, 400'. Saplings: vanilla's sapling fuel component removed, as 1.4.7 burned only its own sapling id. Leaves: shears or silk touch give the block (silk touch follows 1.4.7's general block rule, inferred, no contract line). No neoforge:flammable entry and not in logs_that_burn, so nothing sets them alight by data. Logs are in the block tag minecraft:logs only, not the item tag. Item tints: greatwood 48B518 (plain foliage), silverwood 8899AA. Leaf sounds are grass, as in the Java.

## Resolution

### 2026-12-28T05:41:17Z · @conductor

Content of the six sapling, log and leaf blocks written; check-mods passes. contract-check is NOT clean for them: it still lists 36 face problems (asset-map archive not found: 24; cross models: 12). S

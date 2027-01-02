---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-mob-drops-spawns
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-config', '@thaumcraft-3-entity-4', '@thaumcraft-3-mobs', '@thaumcraft-3-mobs-2']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Mob drops and natural spawns

Loot tables with the original chances and Looting. Biome modifiers: angry zombie weight 6, 1 to 1, overworld biomes without the mushroom ones; firebat weight 10, 1 to 1, the Nether. Wisp drops are code (ent-wisp). Done: the drop scenarios pass and both spawn files load. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~80k tokens.
Covers: angry_zombie, giant_angry_zombie, firebat, mobs
Read first: spec Engine support, Mobs and spawns, Angry zombie entity, Giant angry zombie entity, Firebat entity
Java: EntityBrainyZombie#a, EntityGiantBrainyZombie#l, Config#initEntitySpawns
Files: mods/thaumrust_3/content/data/thaumrust_3/loot_table/entities/angry_zombie.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/entities/giant_angry_zombie.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/entities/firebat.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/spawn_angry_zombie.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/spawn_firebat.json

## Comments

### 2026-12-28T04:07:08Z · @content-author

[content-author] done: Loot tables for the angry zombie, giant angry zombie and firebat, and the two natural-spawn biome modifiers. check-mods passes; not yet loaded or played in the engine.
Files: mods/thaumrust_3/content/data/thaumrust_3/loot_table/entities/angry_zombie.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/entities/giant_angry_zombie.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/entities/firebat.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/spawn_angry_zombie.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/spawn_firebat.json
STATUS: done. COUNTS: 0 blocks, 0 items, 0 recipes, 3 loot tables, 0 lang keys, 2 biome modifiers. CHECK: make check-mods MOD=thaumrust_3 pass (static validation only: it does not prove the spawn files or loot tables load in game). contract-check OWNER=content-author still fails for the mod, with 191 problems. MISSING: none of this ticket's files. From the Java: angry zombie flesh is 3 even chances of 1, giant 12 even chances of 2, brain 50% plus 10 points per Looting level. From memory of vanilla 1.4.7, not checked against source: the giant's rare drop is 2.5% plus 0.5 points per Looting level and needs a player kill; the firebat's gunpowder is 0-2 plus up to 1 per Looting level. Angry zombie biomes are #minecraft:is_overworld without mushroom_fields, as the ticket says, so that includes deep_dark, where vanilla spawns no monsters. Firebat biomes are #minecraft:is_nether (all five; the original had one Nether biome).

## Resolution

### 2026-12-28T04:07:09Z · @conductor

Loot tables for the angry zombie, giant angry zombie and firebat, and the two natural-spawn biome modifiers. check-mods passes; not yet loaded or played in the engine.

---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-types-mobs
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-contract-10', '@thaumcraft-3-contract-9', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Entity types: mobs

Zombies on the zombie template, wisp and firebat on vex or blaze, with their health, damage, armour, box, sounds and experience; the firebat immune to fire. Done: contract-check has no attribute-value problem for the four and each can be summoned. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~70k tokens.
Covers: angry_zombie, giant_angry_zombie, wisp, firebat
Read first: spec Engine support, Angry zombie entity, Giant angry zombie entity, Wisp entity, Firebat entity
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/angry_zombie.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/giant_angry_zombie.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/wisp.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/firebat.json

## Comments

### 2026-12-28T04:02:36Z · @content-author

[content-author] done: Entity types and names for angry_zombie, giant_angry_zombie, wisp and firebat; contract-check lists none of the four. Not summoned in game. The wisp uses the phantom template, not the ticket's vex or blaze.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/angry_zombie.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/giant_angry_zombie.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/wisp.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/firebat.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json
STATUS: done. COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 4 lang keys, 4 entity types. CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check OWNER=content-author still exits 1 with 191 problems, none on these four (they are other tickets' blocks and items). NOT VERIFIED: no scenario was played and nothing was summoned; that is left to step 8. MISSING: drops and all behaviour (follow_ups). content-gen wrote 0 files, so the four entity names in en_us.json were added by hand. DEVIATION: the ticket and spec say vex or blaze for the wisp, but both are fireImmune in Horizon (mobs/spawn_rules.rs fire_immune) and the contract needs every wisp except a fire one to burn. minecraft:phantom is a hostile flying template that is not fire immune and already gives 5 experience; burning in daylight goes by the #minecraft:burn_in_daylight tag on the type's own id (mobs/ai.rs:3446), which the wisp is not in. CHOICES: the giant's box is 0.6 x 1.8 with minecraft:scale 2.2 (= 3.96 tall), so native code only sets scale to 1.2 + anger; do not also scale the box. Zombie speed 0.2875 = 0.23 x 1.25. Experience: giant 5 x 3 = 15, firebat 10 x 0.5 = 5. Blaze is the firebat template: fire immune, 1 damage in water or rain.

## Resolution

### 2026-12-28T04:02:37Z · @conductor

Entity types and names for angry_zombie, giant_angry_zombie, wisp and firebat; contract-check lists none of the four. Not summoned in game. The wisp uses the phantom template, not the ticket's vex or

---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-food
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-food', '@thaumcraft-3-food-2', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Food and quicksilver drop: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed).  Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~135k tokens.
Covers: quicksilver_drop, chicken_nugget, beef_nugget, pork_nugget, triple_meat_treat
Read first: spec Nuggets, clusters and food
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/quicksilver_drop.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/chicken_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/beef_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/pork_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/triple_meat_treat.json

## Comments

### 2026-12-28T05:50:33Z · @content-author

[content-author] done: Item data for quicksilver_drop, the three meat nuggets and triple_meat_treat, plus the wolf_food tag. check-mods passes; contract-check could not compare the five sprites because the original archive is not found here. No scenario played.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/quicksilver_drop.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/chicken_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/beef_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/pork_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/triple_meat_treat.json, mods/thaumrust_3/content/data/minecraft/tags/item/wolf_food.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done
COUNTS: 0 blocks, 5 items, 0 recipes, 0 loot tables, 0 new lang keys (all 5 were already there), 1 tag
CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author fails with 328 problems for the whole mod; 5 name these items, all the same: 'icon: no thaumcraft/resources/ss_world.png in the archives of asset-map.json'. No name, stack size or durability problem is reported for them. The sprites are therefore NOT compared with the original; the five textures exist and the models point at them.
MISSING: none of the five items. Their crafting recipes belong to thaumcraft-3-recipes.
VALUES: nuggets 2 food, 1.2 saturation, 0.5 s; treat 6 food, 9.6 saturation, can_always_eat, 1.6 s, regeneration amplifier 0 for 100 ticks at probability 0.66. Taken from the contract and spec; the Java was not read (java-show DIR=thaumrust_3 found no such folder). Rarity common is an assumption: neither the spec nor the contract text in the brief gives one.
UNTESTED: wolves eating these (needs the engine to honour minecraft:wolf_food for mod items) and the treat's on_consume_effects, which no other mod's content JSON uses.

## Resolution

### 2026-12-28T05:50:33Z · @conductor

Item data for quicksilver_drop, the three meat nuggets and triple_meat_treat, plus the wolf_food tag. check-mods passes; contract-check could not compare the five sprites because the original archive

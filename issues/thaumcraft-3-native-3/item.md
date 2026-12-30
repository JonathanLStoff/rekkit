---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-clusters
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-native', '@thaumcraft-3-native-2', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Native clusters: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed). Smelting of iron and gold clusters to 2 ingots with 1 xp; copper likewise; tin, silver and lead only when a c: tag supplies the ingot. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. No smelting recipes here: it-recipes-crafting (iron, gold) and o3-smelting-bonus (copper, tin, silver, lead) own them. The tin, silver and lead clusters show in the creative tab only when that metal is present (ItemNugget:20-44). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~150k tokens.
Covers: native_iron_cluster, native_gold_cluster, native_copper_cluster, native_tin_cluster, native_silver_cluster, native_lead_cluster
Read first: spec Nuggets, clusters and food
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/native_iron_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/native_gold_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/native_copper_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/native_tin_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/native_silver_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/native_lead_cluster.json

## Comments

### 2026-12-28T05:57:30Z · @content-author

[content-author] done: Six native cluster items defined; iron, gold and copper in the creative tab. check-mods passes. contract-check still reports the icon of each cluster because asset-map.json gives it no archive to compare with; tin, silver and lead are not yet shown in the tab when their metal exists.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/native_iron_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/native_gold_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/native_copper_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/native_tin_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/native_silver_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/native_lead_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done
COUNTS: 0 blocks, 6 items, 0 recipes (owned by it-recipes-crafting and o3-smelting-bonus), 0 loot tables, 6 lang keys (already present)
CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author FAILS: 328 problems mod-wide, 6 of them on these items, all 'icon: no thaumcraft/resources/ss_world.png in the archives of asset-map.json'. The same error is reported for the other items already in the port. No name, stack size or durability problem on the clusters.
Sprites checked outside contract-check: all six PNGs equal sprites 160-164 and 175 of ss_world.png in assets/direwolf20/mods/Thaumcraft.zip, pixel for pixel.
Item models, client items and lang already existed. Template minecraft:iron_nugget, stack 64, rarity common, as quicksilver_drop. No tags added.
Creative tab: iron, gold, copper follow quicksilver_drop (ItemNugget:20-28; copper is always present in vanilla now). Tin, silver and lead were removed from the static tab by hand.
MISSING: conditional tab entries for tin, silver and lead (needs native code).

## Resolution

### 2026-12-28T05:57:30Z · @conductor

Six native cluster items defined; iron, gold and copper in the creative tab. check-mods passes. contract-check still reports the icon of each cluster because asset-map.json gives it no archive to comp

---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:it-recipes-crafting
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-casting-3', '@thaumcraft-3-food-3', '@thaumcraft-3-native-3', '@thaumcraft-3-phials-3', '@thaumcraft-3-research-8', '@thaumcraft-3-resources-5', '@thaumcraft-3-resources-6', '@thaumcraft-3-thaumium-5', '@thaumcraft-3-thaumium-6']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Recipes: crafting and smelting

Apprentice wand (crafted empty), thaumium tools and armour, phials, notes, quicksilver, 3 scribing tools, triple meat treat, cluster smelting. Only recipes whose result is an item of this part or a vanilla item: a block's come with the block. One file each in the listed folder; the read lines hold others too. Ore-dictionary names become c: tags, metas the port's ids. Research keys, vis and aspects exactly as in the Java. Done: every such recipe in these lines has a file, make check-mods is clean, and the count is in the report. Also yours: smelting cinnabar ore, amber ore and magical logs (Config:802-804) and the iron and gold clusters. Skip the two iron nugget recipes (Config:609-610): vanilla has them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Read first: spec 6. Recipes
Java: Config:604-613, Config:802-827, Config:1707-1724, Config:1582-1583, Config:1806-1813
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting

## Comments

### 2026-12-28T14:19:19Z · @content-author

[content-author] done: 24 recipe files: 19 crafting and 5 smelting. With the 20 block recipes already there, the spec's 39 crafting recipes are complete. make check-mods passes; nothing has been crafted or smelted in game.
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/thaumium_helmet.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/thaumium_chestplate.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/thaumium_leggings.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/thaumium_boots.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/thaumium_shovel.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/thaumium_pickaxe.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/thaumium_axe.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/thaumium_hoe.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/thaumium_sword.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/quicksilver.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/amber_from_amber_block.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/amber_from_amber_bricks.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/research_notes.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/glass_phial.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/wand_of_the_apprentice.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/scribing_tools_from_glass_phial.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/scribing_tools_from_glass_bottle.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/scribing_tools_refill.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crafting/triple_meat_treat.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/quicksilver_from_cinnabar_ore.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/amber_from_amber_bearing_stone.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/charcoal_from_magical_logs.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/native_iron_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/native_gold_cluster.json
STATUS: done. COUNTS: 0 blocks, 0 items, 24 recipes (19 crafting, 5 smelting), 0 loot tables, 0 lang keys written by hand. CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author fails with 57 problems, none on an item or recipe of this ticket (see the follow_up). MISSING: none; the iron nugget recipes (Config:609-610) skipped as told. The crafted apprentice wand carries minecraft:custom_data {vis: "0"}: hooks/src/glue/items/casting_wand.rs reads vis as text and fills a wand without the entry to 50, so without it the crafted wand would be full. The names of the recipes shown in the research book match src/research/book.rs. The wand's shard slot takes all six shards (ItemShard metas 0-5, wildcard in Config:1582). Smelting files are in recipe/smelting/, outside the crafting folder the ticket lists, next to the existing smelting/metals/. make content-gen was run for the whole mod, without NAME; of the generated files, four were sampled by timestamp and none was changed by that run, the rest were not checked.

## Resolution

### 2026-12-28T14:19:19Z · @conductor

24 recipe files: 19 crafting and 5 smelting. With the 20 block recipes already there, the spec's 39 crafting recipes are complete. make check-mods passes; nothing has been crafted or smelted in game.

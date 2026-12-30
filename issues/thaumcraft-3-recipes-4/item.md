---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-recipes-golems
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-golem-15', '@thaumcraft-3-golem-16', '@thaumcraft-3-golem-17', '@thaumcraft-3-recipe']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Recipes: golems

30 infusion recipes, one for each kind and core. Only recipes whose result is an item of this part or a vanilla item: a block's come with the block. One file each in the listed folder; the read lines hold others too. Ore-dictionary names become c: tags, metas the port's ids. Research keys, vis and aspects exactly as in the Java. Done: every such recipe in these lines has a file, make check-mods is clean, and the count is in the report. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Read first: spec 6. Recipes
Java: Config:1333-1475
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems

## Comments

### 2026-12-28T06:06:13Z · @content-author

[content-author] done: All 30 golem infusion recipes (Config:1333-1475) written: wood 5, stone 5, clay 5, tallow 4, straw 4, iron guardian 5, advanced stone 1, advanced clay 1. check-mods passes; the recipes have not been loaded or played in game.
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/*.json (30 files)
STATUS: done
COUNTS: 0 blocks, 0 items, 30 recipes, 0 loot tables, 0 lang keys
CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author FAILS with 327 problems; none is about a recipe. They are blocks/items not in the port yet and contract icons whose sheet is not found in the archives (this includes the golem items and cores).
MISSING: none.
Choices: a core is minecraft:custom_data {core: n}, left out for the basic core so that results stack with plain placers (use_items.rs placer_data). The advanced golems need the intelligence-core golem (metas 34 and 18 = core 2) and give a basic-core one. Obfuscated names were worked out from the 1.4.7 id order, checked against up.ax = water bucket, up.aF = leather and amq.ae = wool: amq.bp = stone_bricks, up.aH = brick (the item, not clay_ball), up.aM = slime_ball, up.T = wheat, up.o = iron_ingot. order is the Config line of the add call; recipes of one loop share it and differ by core. recipe_key counts without gaps for tallow (no intelligence) and straw (no strength), as in the Java.
make content-gen was run as the brief says. The number of files its first run wrote was not seen (output cut); a second run wrote 0 and kept 582. All of content/ is untracked in git, so I could not tell whether that first run added mechanical files for other tickets' blocks and items.

## Resolution

### 2026-12-28T06:06:14Z · @conductor

All 30 golem infusion recipes (Config:1333-1475) written: wood 5, stone 5, clay 5, tallow 4, straw 4, iron guardian 5, advanced stone 1, advanced clay 1. check-mods passes; the recipes have not been l

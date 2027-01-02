---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:it-recipes-wands
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-attack-3', '@thaumcraft-3-casting-3', '@thaumcraft-3-recipe', '@thaumcraft-3-world-3']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Recipes: wands

7 wands by infusion. Only recipes whose result is an item of this part or a vanilla item: a block's come with the block. One file each in the listed folder; the read lines hold others too. Ore-dictionary names become c: tags, metas the port's ids. Research keys, vis and aspects exactly as in the Java. Done: every such recipe in these lines has a file, make check-mods is clean, and the count is in the report. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Read first: spec 6. Recipes
Java: Config:1584-1681
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands

## Comments

### 2026-12-28T15:42:12Z · @content-author

[content-author] done: All 7 wand infusion recipes (Config:1584-1681) have a file and match the Java; check-mods passes.
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_the_adept.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_the_thaumaturge.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_fire.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_frost.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_lightning.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_equal_trade.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_excavation.json
STATUS: done. COUNTS: blocks 0, items 0, recipes 7, loot tables 0, lang keys 0. CHECK: make check-mods MOD=thaumrust_3 pass; make content-gen wrote 0 files. make contract-check OWNER=content-author FAILS with 36 problems, none on a wand or a file of this ticket (see follow_ups). MISSING: none. The 7 files were already on disk, uncommitted and without a progress note or report, when this agent started; it compared each with the Java (research, key, vis, aspects, pattern, shard metas 0-4 per the shard contracts, any-damage wands, nether star) and changed nothing. No scenario was played.

## Resolution

### 2026-12-28T15:42:12Z · @conductor

All 7 wand infusion recipes (Config:1584-1681) have a file and match the Java; check-mods passes.

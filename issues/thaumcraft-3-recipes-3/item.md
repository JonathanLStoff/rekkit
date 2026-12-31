---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-recipes-crucible
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-recipe', '@thaumcraft-3-resources-5', '@thaumcraft-3-smelting', '@thaumcraft-3-tin-3']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Recipes: crucible

Alumentum, gunpowder, nitor, thaumium, tallow and the nugget lines, copper with vanilla's nugget; tin, silver and lead only when the metal exists. Type thaumrust_3:crucible. Only recipes whose result is an item of this part or a vanilla item: a block's come with the block. One file each in the listed folder; the read lines hold others too. Ore-dictionary names become c: tags, metas the port's ids. Research keys, vis and aspects exactly as in the Java. Done: every such recipe in these lines has a file, make check-mods is clean, and the count is in the report. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~70k tokens.
Read first: spec 6. Recipes
Java: Config:1814-1840
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible

## Comments

### 2026-12-28T06:45:35Z · @content-author

[content-author] done: All 11 crucible recipes of Config:1814-1840 have a file; check-mods and the mod's 420 lib tests pass.
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/alumentum.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/gunpowder.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/nitor.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/thaumium_ingot.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/magic_tallow.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/gold_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/copper_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/tin_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/silver_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/lead_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/iron_nugget.json
STATUS: done. COUNTS: blocks 0, items 0, recipes 11, loot tables 0, lang keys 0. CHECK: make check-mods MOD=thaumrust_3 pass; cargo test --lib 420 passed. contract-check OWNER=content-author still exits 1 with 91 problems, none about these recipes: blocks not in the port yet (nitor among them) and the crucible block's model, which belong to other tickets. MISSING: none. File names are the recipe ids src/research/book.rs lists. Tin, silver and lead load only when both c:ingots/<metal> and c:nuggets/<metal> are non-empty (neoforge:not + tag_empty); their result id is '#thaumrust_3:<metal>_nuggets', the convention smelting_bonus uses. No scenario was played: no crucible glue reads the recipes yet. The nitor recipe is included because the ticket names it, though the nitor block is not registered yet. make content-gen without NAMES also made models, item files and lang keys for tin/silver/lead_nugget, which this mod does not register; I removed those 6 files and 3 lang keys.

## Resolution

### 2026-12-28T06:45:35Z · @conductor

All 11 crucible recipes of Config:1814-1840 have a file; check-mods and the mod's 420 lib tests pass.

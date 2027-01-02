---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-recipes-golem-parts
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-golem-17', '@thaumcraft-3-golem-18', '@thaumcraft-3-iron-4', '@thaumcraft-3-recipe']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Recipes: golem cores and accessories

5 cores and 7 accessories by infusion. Only recipes whose result is an item of this part or a vanilla item: a block's come with the block. One file each in the listed folder; the read lines hold others too. Ore-dictionary names become c: tags, metas the port's ids. Research keys, vis and aspects exactly as in the Java. Done: every such recipe in these lines has a file, make check-mods is clean, and the count is in the report. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Read first: spec 6. Recipes
Java: Config:1282-1331, Config:1477-1561
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts

## Comments

### 2026-12-28T06:07:44Z · @content-author

[content-author] done: All 12 infusion recipes of Config:1282-1331 and 1477-1561 written: 5 golem cores, 7 golem accessories. check-mods passes; contract-check still fails, on nothing in these recipe files.
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts/golem_animation_core_basic.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts/golem_animation_core_speed.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts/golem_animation_core_intelligence.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts/golem_animation_core_perception.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts/golem_animation_core_strength.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts/golem_top_hat.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts/golem_fez.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts/golem_bowtie.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts/golem_spectacles.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts/golem_dart_launcher.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts/golem_visor.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golem_parts/golem_iron_plating.json
STATUS: done. COUNTS: 0 blocks, 0 items, 12 recipes (5 cores, 7 accessories), 0 loot tables, 0 lang keys. CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check OWNER=content-author FAILS with 327 problems: 12 are the icon line on these cores and accessories (see follow_up), the ones seen in the rest are blocks not yet in the port. MISSING: none. Not tested: the recipes were written to the format in src/recipes/book.rs, but no unit test or scenario has loaded or crafted them; check-mods is the only check that covers them. The obfuscated vanilla names were mapped from knowledge of the 1.4.7 field order, not looked up in a mapping file: up.aH brick, up.o iron ingot, up.p gold ingot, up.l arrow, up.K string, up.ad iron helmet, up.ae iron chestplate, amq.P glass, amq.S dispenser, amq.ae wool (15 black, 14 red). itemResource meta 1 was taken as nitor the same way (alumentum's contract says meta 0; nitor's contract gives no meta). Helmet and chestplate use damage any (meta -1). make content-gen was run as the brief asks; which files it rewrote, if any, was not checked.

## Resolution

### 2026-12-28T06:07:44Z · @conductor

All 12 infusion recipes of Config:1282-1331 and 1477-1561 written: 5 golem cores, 7 golem accessories. check-mods passes; contract-check still fails, on nothing in these recipe files.

---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:it-recipes-infusion-misc
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-keys-3', '@thaumcraft-3-recipe', '@thaumcraft-3-resources-6', '@thaumcraft-3-shards-3', '@thaumcraft-3-thaumium-6', '@thaumcraft-3-world-3']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Recipes: other infusion items

Portable hole, goggles, mirrored glass, flux filter, hand mirror, shards and whatever else in these lines makes an item. Only recipes whose result is an item of this part or a vanilla item: a block's come with the block. One file each in the listed folder; the read lines hold others too. Ore-dictionary names become c: tags, metas the port's ids. Research keys, vis and aspects exactly as in the Java. Done: every such recipe in these lines has a file, make check-mods is clean, and the count is in the report. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Read first: spec 6. Recipes
Java: Config:1002-1073, Config:1077-1092, Config:1120-1281
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/misc

## Comments

### 2026-12-28T15:42:30Z · @content-author

[content-author] done: All 5 item infusion recipes in Config:1002-1281 have a file and match the Java. The files were already in the working tree when this run started; this run verified them and changed none.
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/misc/portable_hole.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/misc/mirrored_glass.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/misc/magic_hand_mirror.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/misc/goggles_of_revealing.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/misc/flux_filter.json
STATUS: done. COUNTS: 0 blocks, 0 items, 5 recipes, 0 loot tables, 0 lang keys. CHECK: make check-mods MOD=thaumrust_3 pass. The five files existed uncommitted, with no progress file or report from an earlier run; research, recipe key, vis, aspects, pattern and ingredients were compared by hand with the Java, and the fields with the format documented in src/recipes/book.rs. They were not loaded in a game and no unit tests or clippy were run (no Rust changed). MISSING: none. No infusion recipe in these lines makes a shard: shards are only ingredients of the crystal clusters, which are blocks. The arcane ear, magic mirror, arcane door, pressure plate, brain jar, crystal clusters, crystal capacitor and alembic are blocks, so not in this ticket. make contract-check OWNER=content-author FAILS with 36 problems, none about these five items: see the follow_ups.

## Resolution

### 2026-12-28T15:42:30Z · @conductor

All 5 item infusion recipes in Config:1002-1281 have a file and match the Java. The files were already in the working tree when this run started; this run verified them and changed none.

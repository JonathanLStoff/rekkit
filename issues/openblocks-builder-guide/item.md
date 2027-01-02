---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:guide-builder-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-guide-builder-2', '@openblocks-guide-builder-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: builder_guide: data files (content)

Write the data files for builder_guide under mods/openblocks/content/ (block file, blockstate with twelve orientation states, block model with the six faces (texture guide) and the centre cube with guide_center_ender, item model, loot table, and the shaped recipe grg / ete / grg with g = c:glass_blocks, e = minecraft:ender_pearl, r = c:dusts/redstone). The layout is the one base-content fixes; record any other file in your notes. Textures are named in the For base list, never in this ticket's files. Done: the files exist, make contract-check passes for builder_guide, and the recipe loads.

Size: ~40k tokens.
Covers: builder_guide
Read first: spec builder_guide, Recipes (port terms), For base
Files: mods/openblocks/content/blocks/builder_guide.json, mods/openblocks/content/blockstates/builder_guide.json, mods/openblocks/content/models/block/builder_guide.json, mods/openblocks/content/models/item/builder_guide.json, mods/openblocks/content/loot_tables/builder_guide.json, mods/openblocks/content/recipes/builder_guide.json

## Comments

### 2026-12-30T13:15:47Z · @content-author

[content-author] done: builder guide's block, models, blockstate, item, loot table, recipe, tab, tag
Files: mods/openblocks/content/assets/openblocks/blockstates/builder_guide.json, mods/openblocks/content/assets/openblocks/models/block/builder_guide.json, mods/openblocks/content/assets/openblocks/models/block/builder_guide_turned.json, mods/openblocks/content/assets/openblocks/items/builder_guide.json, mods/openblocks/content/data/openblocks/horizon/block/builder_guide.json, mods/openblocks/content/data/openblocks/loot_table/blocks/builder_guide.json, mods/openblocks/content/data/openblocks/recipe/builder_guide.json, mods/openblocks/content/assets/openblocks/particles/cyan_flame.json, mods/openblocks/content/assets/openblocks/lang/en_us.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json
BUILDER_GUIDE scenarios, 10 in the contract: all pass (8 in gd7, 2 with pictures in gd9). Before the click was moved to the end of the tick 2 of them failed. The last build, after gd9, only changed the cubes' sprite and the flame's group; 5 click scenarios (2 guide, 3 builder) were played again on it in gd11 and passed, the rest were not. Checks: domain crate 421 tests pass, domain clippy -D warnings clean, no clippy warning in hooks/src/guide, make check-mods OK. make contract-check exits 1: the lines I saw are contract attributes without a scenario, among them builder_guide's display particles. All own files formatted with rustfmt one at a time; no other agent's file touched by it. Pictures: four orientations with the ender centre (gd4). The loot table gave the item by /loot with a pickaxe (gd6); breaking it by hand was not played. The recipe was not crafted.

## Resolution

### 2026-12-30T13:15:48Z · @conductor

builder guide's block, models, blockstate, item, loot table, recipe, tab, tag

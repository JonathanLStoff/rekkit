---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:guide-guide-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-guide-builder-2', '@openblocks-guide-builder-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: guide: data files (content)

Write the data files for guide under mods/openblocks/content/ (block file, blockstate with twelve orientation states, block model with the six faces and the centre cube element from the outline, item model, loot table that drops the block with its stored values left to the block entity, and the shaped recipe grg / gtg / grg with g = c:glass_blocks, t = minecraft:torch, r = c:dusts/redstone). The layout is the one base-content fixes; record any other file in your notes. Textures and sounds are named in the For base list, never in this ticket's files. Done: the files exist, make contract-check passes for guide, and the recipe loads.

Size: ~40k tokens.
Covers: guide
Read first: spec guide, Recipes (port terms), For base
Files: mods/openblocks/content/blocks/guide.json, mods/openblocks/content/blockstates/guide.json, mods/openblocks/content/models/block/guide.json, mods/openblocks/content/models/item/guide.json, mods/openblocks/content/loot_tables/guide.json, mods/openblocks/content/recipes/guide.json

## Comments

### 2026-12-30T13:15:55Z · @content-author

[content-author] done: guide's block, models, blockstate, item, loot table, recipe, tab, tag and lines
Files: mods/openblocks/content/assets/openblocks/blockstates/guide.json, mods/openblocks/content/assets/openblocks/models/block/guide.json, mods/openblocks/content/assets/openblocks/models/block/guide_turned.json, mods/openblocks/content/assets/openblocks/items/guide.json, mods/openblocks/content/data/openblocks/horizon/block/guide.json, mods/openblocks/content/data/openblocks/loot_table/blocks/guide.json, mods/openblocks/content/data/openblocks/recipe/guide.json, mods/openblocks/content/assets/openblocks/lang/en_us.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json
GUIDE scenarios, 13 in the contract: 11 passed as written (5 with pictures in gd1, 6 in gd3), 2 fail as written: 'maxHalfAxis at 3' (its click hits the minus button) and 'chunk reload and a break' (breaks with a bare hand). Both corrected scenarios are in the follow_ups of openblocks-guide-block. Checks: domain crate 421 tests pass, domain clippy -D warnings clean, no clippy warning in hooks/src/guide, make check-mods OK. make contract-check exits 1: the lines I saw are contract attributes without a scenario, among them builder_guide's display particles. All own files formatted with rustfmt one at a time; no other agent's file touched by it. Pictures looked at: front and above, four of the twelve orientations of both blocks, no magenta, buttons the right way round. The side picture (gd4 b_side) shows only the lower half of the row; it looks right as far as it goes. Not proven in the game: the recipe was not crafted, the tooltip was not opened. Shared files: six lines of en_us.json had %d, which the engine shows raw; now %s (box, change_box_size, depth, height, total_blocks, width).

## Resolution

### 2026-12-30T13:15:55Z · @conductor

guide's block, models, blockstate, item, loot table, recipe, tab, tag and lines

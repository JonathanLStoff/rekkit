---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-drawingtable-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-squeegee-stencil', '@openblocks-squeegee-stencil-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: drawing table: data files (content)

Write the data files for drawingtable under mods/openblocks/content/ (block with wood material, four facings, blockstate, block model with the top and front faces, item model, loot table, shaped recipe sks / pcp / ppp with planks, a crafting table, the unprepared stencil and the sketching pencil (both openblocks ids from base)). Textures in the For base list, never in this ticket's files.

Size: ~30k tokens.
Covers: drawingtable
Read first: spec drawingtable
Files: mods/openblocks/content/blocks/drawingtable.json, mods/openblocks/content/blockstates/drawingtable.json, mods/openblocks/content/models/block/drawingtable.json, mods/openblocks/content/models/item/drawingtable.json, mods/openblocks/content/loot_tables/drawingtable.json, mods/openblocks/content/recipes/drawingtable.json

## Comments

### 2026-12-30T15:05:08Z · @content-author

[content-author] done: The drawing table has its block, model with the front to the player, item, recipe, loot table, menu file and tags.
Files: mods/openblocks/content/data/openblocks/horizon/block/drawingtable.json, mods/openblocks/content/data/openblocks/horizon/menu/drawingtable.json, mods/openblocks/content/assets/openblocks/blockstates/drawingtable.json, mods/openblocks/content/assets/openblocks/models/block/drawingtable.json, mods/openblocks/content/assets/openblocks/items/drawingtable.json, mods/openblocks/content/data/openblocks/loot_table/blocks/drawingtable.json, mods/openblocks/content/data/openblocks/recipe/drawingtable.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/data/minecraft/tags/block/mineable/axe.json
Played: pdB without a window: four directions, placed by a player, crafted, all passed; pmF: crafted, persistence, and the unprepared stencil's four scenarios passed as written. pp breaks (pbB): it drops itself. Drop of the table with two stencils in it: passed in pbB; in pdH and pmF items had rolled out of the player's reach. pzD ran both drop proofs: both passed. Looked at: three tables turned three ways and one in the hand (pdD): top and sides right. The front was seen only at a slant; a person should look at it once from the front. Shared files were changed with the Edit tool only, own lines only. cargo test (485 passed), cargo clippy on the rules (no warning), make check-mods: pass. make hooks-cargo CMD=clippy: no error; its 4 other warnings are in files of other agents.

## Resolution

### 2026-12-30T15:05:08Z · @conductor

The drawing table has its block, model with the front to the player, item, recipe, loot table, menu file and tags.

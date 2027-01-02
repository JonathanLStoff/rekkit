---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-projector-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-projector-contract', '@openblocks-projector-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: projector: data files (content)

The block and its two shaped recipes: the block JSON (iron, half-height, not a cube), the blockstate with the active bit, the block and item models (stone slab faces, top and bottom), the loot table (the slot's map drops through the block), and the recipes grl / iri / srs and lrg / iri / srs (s any stone slab, r c:dusts/redstone, g c:dusts/glowstone, i c:ingots/iron, l c:gems/lapis). The second recipe (recipes/projector_mirrored.json) is in maps-projector-recipe-content. Done: the files exist and make contract-check is clean for projector; the recipes load in a world.

Size: ~40k tokens.
Covers: projector
Read first: spec projector (block), projector (tile entity), projector (block, two shaped recipes, `Config.java:583-596`)
Files: mods/openblocks/content/blocks/projector.json, mods/openblocks/content/blockstates/projector.json, mods/openblocks/content/models/block/projector.json, mods/openblocks/content/models/item/projector.json, mods/openblocks/content/loot_tables/projector.json, mods/openblocks/content/recipes/projector.json

## Comments

### 2026-12-30T22:42:17Z · @content-author

[content-author] partial: INTERIM, work goes on: Block, models, loot table and first recipe are written; not loaded in a game yet.
Files: mods/openblocks/content/data/openblocks/horizon/block/projector.json, mods/openblocks/content/data/openblocks/horizon/menu/projector.json, mods/openblocks/content/data/openblocks/recipe/projector.json, mods/openblocks/content/data/openblocks/loot_table/blocks/projector.json
INTERIM report, written while build 1 waits for the engine lock; it will be replaced. TEST: cargo test (filter maps) 64 passed; hooks cargo check passes. NOT DONE: clippy, any game run. The source still holds temporary checksum logging (lines marked ZZ in hooks/src/maps/data.rs and builder.rs) that must go before a commit.

## Resolution

### 2026-12-30T23:29:49Z · @conductor

mj1 and mj7: placed, half a block high, recipe, breaking drops the map.

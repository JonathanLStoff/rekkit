---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:simple-path-content
- mod:openblocks
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-ladder-path', '@openblocks-ladder-path-2']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: path: data files (content)

Write the data files for path under mods/openblocks/content/ (block or item file, blockstate, models, item model, loot table, recipes; the layout is the one base-content fixes; record any other file in your notes). Textures and sounds are named in the For base list of the part outline, never in this ticket's files.

Size: ~40k tokens.
Covers: path
Read first: spec path
Files: mods/openblocks/content/blocks/path.json, mods/openblocks/content/blockstates/path.json, mods/openblocks/content/models/block/path.json, mods/openblocks/content/models/item/path.json, mods/openblocks/content/loot_tables/path.json, mods/openblocks/content/recipes/path.json

## Comments

### 2026-12-30T03:12:51Z · @content-author

[content-author] partial: All data files of the path are written, with 16 baked models; none has been checked (no check-mods or contract-check since) or seen in the game.
Files: mods/openblocks/content/data/openblocks/horizon/block/path.json, mods/openblocks/content/assets/openblocks/blockstates/path.json, mods/openblocks/content/assets/openblocks/models/block/path.json, mods/openblocks/content/assets/openblocks/models/block/path_1.json to path_15.json, mods/openblocks/content/assets/openblocks/items/path.json, mods/openblocks/content/data/openblocks/loot_table/blocks/path.json, mods/openblocks/content/data/openblocks/recipe/path.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
The models are baked by target/fleet/scratch/openblocks-path-data/bake.py with the numbers of BlockPathRenderer#renderWorldBlock and Java's random generator, each for one real position; they have 2 to 8 boxes. path.json is position 0,0,0, which is what the original draws in the inventory. The blockstate lists all 16, and I rely on the game picking one by position; that is not yet seen.

No collision, selection box 0.1 tall, recipe 2 paths from c:stones and c:cobblestones.

LEFT: make check-mods, make contract-check OWNER=content-author, a drawn picture of a field of paths and of the item in the inventory.

### 2026-12-30T03:12:52Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T03:52:39Z · @domain-builder

[domain-builder] done: Data of the path: block, 16 scatter models, item, loot, recipe, creative tab
Files: mods/openblocks/content/data/openblocks/horizon/block/path.json, mods/openblocks/content/assets/openblocks/blockstates/path.json, mods/openblocks/content/assets/openblocks/models/block/path.json, mods/openblocks/content/assets/openblocks/models/block/path_1.json, mods/openblocks/content/assets/openblocks/models/block/path_2.json, mods/openblocks/content/assets/openblocks/models/block/path_3.json, mods/openblocks/content/assets/openblocks/models/block/path_4.json, mods/openblocks/content/assets/openblocks/models/block/path_5.json, mods/openblocks/content/assets/openblocks/models/block/path_6.json, mods/openblocks/content/assets/openblocks/models/block/path_7.json, mods/openblocks/content/assets/openblocks/models/block/path_8.json, mods/openblocks/content/assets/openblocks/models/block/path_9.json, mods/openblocks/content/assets/openblocks/models/block/path_10.json, mods/openblocks/content/assets/openblocks/models/block/path_11.json, mods/openblocks/content/assets/openblocks/models/block/path_12.json, mods/openblocks/content/assets/openblocks/models/block/path_13.json, mods/openblocks/content/assets/openblocks/models/block/path_14.json, mods/openblocks/content/assets/openblocks/models/block/path_15.json, mods/openblocks/content/assets/openblocks/items/path.json, mods/openblocks/content/data/openblocks/loot_table/blocks/path.json, mods/openblocks/content/data/openblocks/recipe/path.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Drawn as block and item. In no mining tag on purpose: its material is ground, OpenBlock sets no harvest tool, and 1.7.10's shovel is fast only on its own list of blocks (that list from memory of vanilla). The models' parent is now minecraft:block/cube, which contract-check asks for. The recipe was not crafted in the game.

## Resolution

### 2026-12-30T03:52:39Z · @conductor

Data of the path: block, 16 scatter models, item, loot, recipe, creative tab

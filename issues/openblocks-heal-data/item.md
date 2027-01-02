---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:simple-heal-content
- mod:openblocks
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-heal-spongeonastick', '@openblocks-heal-spongeonastick-2']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: heal: data files (content)

Write the data files for heal under mods/openblocks/content/ (block or item file, blockstate, models, item model, loot table, recipes; the layout is the one base-content fixes; record any other file in your notes). Textures and sounds are named in the For base list of the part outline, never in this ticket's files.

Size: ~30k tokens.
Covers: heal
Read first: spec heal
Files: mods/openblocks/content/blocks/heal.json, mods/openblocks/content/blockstates/heal.json, mods/openblocks/content/models/block/heal.json, mods/openblocks/content/models/item/heal.json, mods/openblocks/content/loot_tables/heal.json, mods/openblocks/content/recipes/heal.json

## Comments

### 2026-12-30T03:12:42Z · @content-author

[content-author] partial: All data files of the healer are written and make check-mods passed with them; contract-check for content-author was not run and no picture was looked at.
Files: mods/openblocks/content/data/openblocks/horizon/block/heal.json, mods/openblocks/content/assets/openblocks/blockstates/heal.json, mods/openblocks/content/assets/openblocks/models/block/heal.json, mods/openblocks/content/assets/openblocks/items/heal.json, mods/openblocks/content/data/openblocks/loot_table/blocks/heal.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
FILES TO COPY for a plain block: horizon/block/heal.json is the only one written by hand; make content-gen wrote the rest. No recipe: the original has none.

SHARED FILE CHANGED: make content-gen added heal (and later ladder and path) to the creative tab file.

FROM MEMORY, NOT FROM A LINE I READ: explosion resistance 1.0 (1.7.10 derives it from the hardness) and requires_tool true (material rock needs a pickaxe).

NEEDED IN A SHARED FILE: openblocks:heal in data/minecraft/tags/block/mineable/pickaxe.json. Without it no tool counts as the right one and the block should drop nothing in survival. en_us already has the name.

LEFT: make contract-check MOD=openblocks OWNER=content-author; a look at the drawn block.

### 2026-12-30T03:12:44Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T03:52:31Z · @domain-builder

[domain-builder] done: Data of the healer: block, model, item, loot, pickaxe tag, creative tab
Files: mods/openblocks/content/data/openblocks/horizon/block/heal.json, mods/openblocks/content/assets/openblocks/blockstates/heal.json, mods/openblocks/content/assets/openblocks/models/block/heal.json, mods/openblocks/content/assets/openblocks/items/heal.json, mods/openblocks/content/data/openblocks/loot_table/blocks/heal.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Drawn as block and as item, as the original's texture. Tag: pickaxe (material rock). No recipe, as the original.

## Resolution

### 2026-12-30T03:52:31Z · @conductor

Data of the healer: block, model, item, loot, pickaxe tag, creative tab

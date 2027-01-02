---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:world-item_dropper-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-item-dropper', '@openblocks-item-dropper-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Item Dropper: block, model, recipe data

Block data for item_dropper under mods/openblocks/content/: the block and its blockstate (facing), the block model with DOWN itemDropper_down (the other faces as the spec says: not checked, so the OpenBlock default is kept and noted), the item model, and the shaped recipe from the spec's table (iron ingot, cobblestone, redstone dust, hopper). Done: the files parse and make contract-check is clean for the data-level scenarios of item_dropper.

Size: ~40k tokens.
Covers: item_dropper
Read first: spec item_dropper, For base
Files: mods/openblocks/content/blocks/item_dropper.json, mods/openblocks/content/blockstates/item_dropper.json, mods/openblocks/content/models/block/item_dropper.json, mods/openblocks/content/models/item/item_dropper.json, mods/openblocks/content/recipes/item_dropper.json

## Comments

### 2026-12-30T09:27:12Z · @content-author

[content-author] done: Item Dropper data: block, model, item, recipe, loot, menu, pickaxe tag, creative tab.
Files: mods/openblocks/content/data/openblocks/horizon/block/item_dropper.json, mods/openblocks/content/data/openblocks/recipe/item_dropper.json, mods/openblocks/content/data/openblocks/loot_table/blocks/item_dropper.json, mods/openblocks/content/assets/openblocks/blockstates/item_dropper.json, mods/openblocks/content/assets/openblocks/items/item_dropper.json, mods/openblocks/content/assets/openblocks/models/block/item_dropper.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/data/openblocks/horizon/menu/item_dropper.json
TEST: make check-mods MOD=openblocks pass; make contract-check MOD=openblocks names nothing for this block; played: placed with nine slots, recipe (run wdr1), textures drawn (run wsc1). Looked at from the side and from below (runs wsc1, wky1): plain sides, the hole with its orange rim below.

## Resolution

### 2026-12-30T09:27:12Z · @conductor

Item Dropper data: block, model, item, recipe, loot, menu, pickaxe tag, creative tab.

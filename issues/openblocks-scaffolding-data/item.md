---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:simple-scaffolding-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-ladder-path', '@openblocks-ladder-path-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: scaffolding: data files (content)

Write the data files for scaffolding under mods/openblocks/content/ (block or item file, blockstate, models, item model, loot table, recipes; the layout is the one base-content fixes; record any other file in your notes). Textures and sounds are named in the For base list of the part outline, never in this ticket's files.

Size: ~30k tokens.
Covers: scaffolding
Read first: spec scaffolding
Files: mods/openblocks/content/blocks/scaffolding.json, mods/openblocks/content/blockstates/scaffolding.json, mods/openblocks/content/models/block/scaffolding.json, mods/openblocks/content/models/item/scaffolding.json, mods/openblocks/content/loot_tables/scaffolding.json, mods/openblocks/content/recipes/scaffolding.json

## Comments

### 2026-12-30T05:09:51Z · @content-author

[content-author] done: Scaffolding: block, model, loot, recipe, fuel value; and the two leftovers of the jaded ladder
Files: mods/openblocks/content/data/openblocks/horizon/block/scaffolding.json, mods/openblocks/content/assets/openblocks/blockstates/scaffolding.json, mods/openblocks/content/assets/openblocks/models/block/scaffolding.json, mods/openblocks/content/assets/openblocks/items/scaffolding.json, mods/openblocks/content/data/openblocks/loot_table/blocks/scaffolding.json, mods/openblocks/content/data/openblocks/recipe/scaffolding.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/data/openblocks/horizon/block/ladder.json, mods/openblocks/content/assets/openblocks/models/item/ladder.json, mods/openblocks/content/assets/openblocks/items/ladder.json
Template glass: not opaque, light passes, no face drawn against another scaffolding (seen in a drawn picture of two stacked ones; the X pattern is the original's texture). Random ticks on, lights beside lava (Material.cloth), stone sound.
BURN TIME, for the other groups: a block's or item's own file takes `"components": {"minecraft:cooking_fuel": {"burn_time": 100, "speed_multiplier": 1.0}}`; no code, no hook.
LADDER LEFTOVERS: the ladder burns 300 ticks the same way (played: see the ladder scenario in the scaffolding-tick report); its item has its own model, a plate from 6.5 to 9.5 pixels (seen in the hotbar).
Other blocks of Material.wood in this mod need the same component. For a person: the stone sound. contract-check: nothing for this name. check-mods fails for the mod on one key of ropeladder.json, see the ropeladder-data report.

## Resolution

### 2026-12-30T05:09:51Z · @conductor

Scaffolding: block, model, loot, recipe, fuel value; and the two leftovers of the jaded ladder

---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:simple-ladder-content
- mod:openblocks
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-ladder-path', '@openblocks-ladder-path-2']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: ladder: data files (content)

Write the data files for ladder under mods/openblocks/content/ (block or item file, blockstate, models, item model, loot table, recipes; the layout is the one base-content fixes; record any other file in your notes). Textures and sounds are named in the For base list of the part outline, never in this ticket's files.

Size: ~30k tokens.
Covers: ladder
Read first: spec ladder
Files: mods/openblocks/content/blocks/ladder.json, mods/openblocks/content/blockstates/ladder.json, mods/openblocks/content/models/block/ladder.json, mods/openblocks/content/models/item/ladder.json, mods/openblocks/content/loot_tables/ladder.json, mods/openblocks/content/recipes/ladder.json

## Comments

### 2026-12-30T03:12:49Z · @content-author

[content-author] partial: All data files of the jaded ladder are written; none has been checked (no check-mods or contract-check since) or seen in the game.
Files: mods/openblocks/content/data/openblocks/horizon/block/ladder.json, mods/openblocks/content/assets/openblocks/blockstates/ladder.json, mods/openblocks/content/assets/openblocks/models/block/ladder.json, mods/openblocks/content/assets/openblocks/models/block/ladder_top.json, mods/openblocks/content/assets/openblocks/models/block/ladder_open.json, mods/openblocks/content/assets/openblocks/items/ladder.json, mods/openblocks/content/data/openblocks/loot_table/blocks/ladder.json, mods/openblocks/content/data/openblocks/recipe/ladder.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Template minecraft:oak_trapdoor with the shapes of BlockLadder#func_150117_b for every facing, half and open state. `facing` is the side the open panel stands on, as the contract has it: the opposite of the game's own trapdoors. Do not run content-gen for the blockstate again: it writes four rotated plates without the open state.

Hardness 3.0 is from the Java; explosion resistance 3.0 follows from it by the 1.7.10 rule as I remember it.

LEFT: make check-mods, make contract-check OWNER=content-author, and a drawn picture of the closed, top and open forms (the texture has holes: check that they are see-through).

NEEDED IN A SHARED FILE: probably openblocks:ladder in minecraft:mineable/axe (material wood).

### 2026-12-30T03:12:49Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T03:52:36Z · @domain-builder

[domain-builder] done: Data of the jaded ladder: block with shapes, blockstate, models, item, loot, recipe, axe tag, creative tab
Files: mods/openblocks/content/data/openblocks/horizon/block/ladder.json, mods/openblocks/content/assets/openblocks/blockstates/ladder.json, mods/openblocks/content/assets/openblocks/models/block/ladder.json, mods/openblocks/content/assets/openblocks/models/block/ladder_open.json, mods/openblocks/content/assets/openblocks/models/block/ladder_top.json, mods/openblocks/content/assets/openblocks/items/ladder.json, mods/openblocks/content/data/openblocks/loot_table/blocks/ladder.json, mods/openblocks/content/data/openblocks/recipe/ladder.json, mods/openblocks/content/data/minecraft/tags/block/mineable/axe.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
Drawn open (south, east, west), shut at the bottom and top, and as an item: ladder.png on every side with its holes. The shut variants now carry y and uvlock too, which contract-check asks for; the look is the same. Tag: axe (material wood). The recipe was not crafted in the game.

## Resolution

### 2026-12-30T03:52:37Z · @conductor

Data of the jaded ladder: block with shapes, blockstate, models, item, loot, recipe, axe tag, creative tab

---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-donation_station-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-flag-donation', '@openblocks-flag-donation-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: donation_station: data files (content)

Write the data files for donation_station under mods/openblocks/content/donation_station/: the block file (material rock, not opaque, four directions, selection box 0.2..0.8 x, 0.25..0.85 y, 0.2..0.8 z), the blockstate with no block model (the piggy is drawn by its tile entity), the item model of the default item block, the loot table (the block drops itself; the inventory is dropped by OpenBlock) and the recipe: 1 station from porkchop (minecraft:porkchop, the edges) around c:chests/wooden (the centre) in the shape ppp / pcp / ppp. The chest entry of the loot setting is not here: it is the code ticket's. Record any other file in your notes. Done: the files are valid and the recipe is the one named.

Size: ~40k tokens.
Covers: donation_station
Read first: spec donation_station, For base
Java: BlockDonationStation
Files: mods/openblocks/content/donation_station/block.json, mods/openblocks/content/donation_station/blockstate.json, mods/openblocks/content/donation_station/item_model.json, mods/openblocks/content/donation_station/loot_table.json, mods/openblocks/content/donation_station/recipe.json

## Comments

### 2026-12-30T09:16:24Z · @content-author

[content-author] done: Donation station's data: block, item model of the piggy, recipe, loot, menu, tag, creative tab.
Files: mods/openblocks/content/assets/openblocks/blockstates/donation_station.json, mods/openblocks/content/assets/openblocks/models/block/donation_station.json, mods/openblocks/content/assets/openblocks/models/item/donation_station.json, mods/openblocks/content/assets/openblocks/items/donation_station.json, mods/openblocks/content/data/openblocks/horizon/block/donation_station.json, mods/openblocks/content/data/openblocks/horizon/menu/donation_station.json, mods/openblocks/content/data/openblocks/loot_table/blocks/donation_station.json, mods/openblocks/content/data/openblocks/recipe/donation_station.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/assets/openblocks/lang/en_us.json
TEST: cargo test (232 passed), cargo clippy, hooks test (19 passed) and clippy, check-mods: all pass at the end. IN GAME: recipe and four directions passed in run decs7; the item looked at in a chest (decs8). contract-check still says 'the model draws nothing' and 'does not turn', as for fan and tank: the piggy is drawn by code. NOT PROVEN: mining by hand and with a pickaxe.

## Resolution

### 2026-12-30T09:16:25Z · @conductor

Donation station's data: block, item model of the piggy, recipe, loot, menu, tag, creative tab.

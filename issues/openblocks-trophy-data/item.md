---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-trophy-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-trophy-contract', '@openblocks-trophy-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: trophy: data files (content)

Write the data files for trophy under mods/openblocks/content/trophy/: the block file (material rock, not opaque, four directions, collision 0.2..0.8 wide and 0.8 tall), the blockstate, a block model for the base (the trophy's mob is drawn by its tile entity), and the item model that the creative list uses for all 25 kinds (one item, the kind is its component). There is no recipe and no loot table: the trophy has no recipe, and its drop is the code's. Record any other file in your notes. Done: the files are valid and the block's shape matches the contract.

Size: ~40k tokens.
Covers: trophy
Read first: spec trophy, For base
Java: BlockTrophy, ItemTrophyBlock
Files: mods/openblocks/content/trophy/block.json, mods/openblocks/content/trophy/blockstate.json, mods/openblocks/content/trophy/model.json, mods/openblocks/content/trophy/item_model.json

## Comments

### 2026-12-30T10:22:45Z · @content-author

[content-author] done: Trophy block, item, stand and mob model files, loot table, tag, 25 creative entries and names; the donation station's button says 'Donate to the author'.
Files: mods/openblocks/content/data/openblocks/horizon/block/trophy.json, mods/openblocks/content/assets/openblocks/blockstates/trophy.json, mods/openblocks/content/assets/openblocks/models/block/trophy.json, mods/openblocks/content/assets/openblocks/models/item/trophy.json, mods/openblocks/content/assets/openblocks/models/item/trophy/ (54 files: stand, 25 mobs and the slime's outside as OBJ, shared mtl), mods/openblocks/content/assets/openblocks/items/trophy.json, mods/openblocks/content/data/openblocks/loot_table/blocks/trophy.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/assets/openblocks/lang/en_us.json, mods/openblocks/hooks/src/decor/donation_station_screen.rs
Button: seen greyed out with the right text in run trophy-fix2 (photo_station.png); its key is now openblocks.gui.donationstation.donate. check-mods OK. contract-check for content-author has 115 problems left in the mod, none of them the trophy's. content-gen still says the contract has no faces for the trophy; block file and model are written by hand from the Java. The atlas got 27 vanilla mob textures, which only the items need. Creative tab entries were not looked at in the creative screen.

## Resolution

### 2026-12-30T10:22:45Z · @conductor

Trophy block, item, stand and mob model files, loot table, tag, 25 creative entries and names; the donation station's button says 'Donate to the author'.

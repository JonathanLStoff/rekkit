---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-charged
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-attack', '@thaumcraft-3-attack-2', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Attack wands: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed). Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Covers: wand_of_fire, wand_of_lightning, wand_of_frost
Read first: spec Charged wands, Wand of Fire, Wand of Lightning, Wand of Frost
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_fire.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_lightning.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_frost.json

## Comments

### 2026-12-28T05:48:53Z · @content-author

[content-author] done: Item definitions, handheld models and creative-tab entries for the Wands of Fire, Lightning and Frost; check-mods passes. contract-check still lists one icon line for each wand, caused by asset-map.json, not by these files.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_fire.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_lightning.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wand_of_frost.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wand_of_fire.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wand_of_lightning.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/wand_of_frost.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: 0 blocks, 3 items, 0 recipes, 0 loot tables, 0 new lang keys (3 already there). CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author does NOT come back clean: 328 problems for the mod, of which each of these wands has exactly one: 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json' (109 entries have the same line). No name, stack size or durability problem is listed for them. The three textures were compared with the original sheet in assets/direwolf20/mods/Thaumcraft.zip, cells 131-133. Items: iron_ingot template (inert), stack 1, rare, max_damage 2000, enchantable 5, no repairable component (ItemWandBasic). The model parent was changed by hand from the generated item/generated to item/handheld, as the mod's three other wands have; ItemWandBasic#n_:18-21 is read as isFull3D. There is deliberately no minecraft:consumable: a full pull would use up the wand. No in-game scenario was run. MISSING: none.

## Resolution

### 2026-12-28T05:48:53Z · @conductor

Item definitions, handheld models and creative-tab entries for the Wands of Fire, Lightning and Frost; check-mods passes. contract-check still lists one icon line for each wand, caused by asset-map.js

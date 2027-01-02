---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:bl-tex-totem
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: obsidian totem and tile

From ss_world.png, in the order of the files: 41, 42, 43, 44, 45, 46. Bring them from thaumcraft/resources/ in the archive as the asset pipeline does and note the source of each. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Covers: obsidian_totem, obsidian_tile
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_tile.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_carving_0.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_carving_1.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_carving_2.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_carving_3.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_body.png

## Comments

### 2026-12-28T05:40:40Z · @asset-smith

[asset-smith] done: Sliced the obsidian tile and totem textures from the original ss_world.png (sprites 41-47): the ticket's six files plus the four names the current models reference.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_tile.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_tile_all.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_carving_0.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_carving_1.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_carving_2.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_carving_3.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_body.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_side.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_bottom.png
STATUS: done
TEXTURES: 10 block, 0 item, 0 gui
SOUNDS: 0
UNMAPPED: none
GENERATED: none
Source of each (thaumcraft/resources/ss_world.png in Thaumcraft.zip, recorded in asset-map.json, origin original): obsidian_tile and obsidian_tile_all 41; carving_0..3 42..45; body 46; side 47; top and bottom 41. Confirmed in BlockCosmeticSolid.d(): totem above -> 46; else totem below -> 42 + abs((side + x%4 + z%4 + y%4) % 4); else 47. Top and bottom are always 41.
The ticket lists only six files and omits sprite 47 (the lone totem's side), but the contract and model need it, so I added it with the other model-referenced names. obsidian_tile.png duplicates obsidian_tile_all.png and no model uses it yet.
Checks: contract-check OWNER=asset-smith passes. check-mods COMPLETE=1 still FAILS with 50 missing assets, none for obsidian_totem or obsidian_tile: they are arcane_pressure_plate, crucible, infernal_furnace, empty_space, alumentum and iron_golem_guardian textures, tallow_candle_drips and pressure plate particles, and creative tab entries.
Licence: spec open question 1 is still unsettled; a person must settle it before this original art ships.

## Resolution

### 2026-12-28T05:40:40Z · @conductor

Sliced the obsidian tile and totem textures from the original ss_world.png (sprites 41-47): the ticket's six files plus the four names the current models reference.

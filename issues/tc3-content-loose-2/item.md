---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:content-author
- ticket
- needs-split
blocked_by: ['@tc3-tex-missing']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: loose ends of the content, second round

Only files under mods/thaumrust_3/content/. Do these:
- Point the plant and tallow candle models at the sliced textures, with tint and wick (point-plant-tallow)
- point the amber, warded and arcane wood models at the sliced textures (thaumcraft-3-point)
- two sets of texture names for logs and leaves (thaumcraft-3-two-2)
- log blockstate has no axis variants (thaumcraft-3-log)
- obsidian totem body and carving textures are not used by any model (thaumcraft-3-obsidian-2)
- warded_jar model names a texture that does not exist (warded_jar_all); use the jar.png sheet (warded-jar-model)
- the arcane door item is drawn as a cube (thaumcraft-3-arcane-30)
- crystal clusters use vanilla glass sounds instead of the mod's crystal sound (thaumcraft-3-crystal-13)
- 11 block models have elements but no particle texture (thaumcraft-3-11-2)
- tallow_candle_drips_* and arcane_pressure_plate_pressed models need a particle texture (thaumcraft-3-tallow-7)
- Particle texture missing in the tallow candle drip and pressed pressure plate models (particle-texture-missing)
- the five other golem placers need the same core overlay item model (thaumcraft-3-five)
- nitor's item should show its flat sprite ss_world.png#209 (thaumcraft-3-nitors)
- item models do not use the overlay layers (thaumcraft-3-item-94)
- content-gen writes no tint for contract items whose notes give a colour (thaumcraft-3-content-2)
- add the entity type files of the magic item and the following item (thaumcraft-3-add-8)
- Top Hat, Spectacles, Bowtie and Fez lack the 'Accessory: ' name prefix (thaumcraft-3-top)
- thaumaturges robe, leggings and boots must take enchanted_fabric as anvil repair material (thaumcraft-3-thaumaturges)
- equipment assets (assets/thaumrust_3/equipment/*.json) for thaumium, robes, goggles and bootstraveler (thaumcraft-3-equipment)
- leave the crystal core's resting model and the capacitor's eight crystals out of the world models: the renderer draws them (thaumcraft-3-leave, thaumcraft-3-take)
 Detail of each: issues/<name>/item.md. Some may be done already by a later ticket: check first and say so in the report.
Done: each line is true, `make check-mods MOD=thaumrust_3` passes, and `make contract-check MOD=thaumrust_3 OWNER=content-author` lists nothing for the blocks and items named here except cross models and models with elements, which the tool refuses wrongly.

## Comments

### 2026-12-28T17:25:44Z · @content-author

[content-author] partial: Every line of the ticket is true in content/ except the crystal clusters' sound, which JSON cannot give (it needs a native sound_type part). check-mods passes; nothing was looked at in the game.
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/crystal_core.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/crystal_capacitor.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/crystal_core_world.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/crystal_capacitor_shell.json, mods/thaumrust_3/content/assets/thaumrust_3/items/advanced_clay_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/advanced_stone_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/advanced_clay_golem_worker_core_1.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/advanced_clay_golem_worker_core_2.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/advanced_clay_golem_worker_core_3.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/advanced_clay_golem_worker_core_4.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/advanced_stone_golem_worker_core_1.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/advanced_stone_golem_worker_core_2.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/advanced_stone_golem_worker_core_3.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/advanced_stone_golem_worker_core_4.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_log.png (deleted), mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_log.png (deleted), mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_leaves.png (deleted), mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_leaves.png (deleted)
COUNTS: 0 new blocks, items, recipes, loot tables or lang keys; 10 models added, 2 blockstates and 2 item definitions changed, 4 textures deleted.
CHECK: make check-mods MOD=thaumrust_3 pass. With COMPLETE=1 it fails on 2 creative tab entries (follow_up).
DONE NOW: (1) log and leaf textures: kept the names the models use (_side, _top, _bottom, _all), deleted the 4 unused files, byte for byte the same as the kept _side / _all ones. Their asset-map.json slices remain, outside content/ (follow_up). (2) advanced clay and stone golem placers show the core overlay, like the wood, clay and stone ones (ItemGolemPlacer:32-34 does it for every kind). The iron golem guardian was not changed. (3) crystal_core: the blockstate names a new model with only a particle; the item keeps the full model. render_shape was tried first: horizon reads it inside properties, but scripts/pack_mod.py refuses the key (follow_up). (4) crystal_capacitor: the blockstate names a model without the 8 'crystal' elements; the item keeps the full one.
ALREADY DONE before this ticket, checked in the files: plant and candle models (tint, wick); amber, warded and arcane wood models, with the warded glass frame; log axis variants; totem body and carving models; warded_jar on jar.png; arcane door and nitor item sprites; particle textures of the drip and pressed plate models (no model with elements lacks one, no mod texture named by a model is missing); overlays of research_notes, discovery, essentia_phial, thaumometer and the wood, clay, stone, tallow and straw placers; entity type files magic_item and following_item; 'Accessory: ' names; enchanted_fabric repair on robe, leggings and boots; the four equipment files (asset_id read on the three robe pieces, thaumium chestplate, goggles and traveller's boots).
TINTS: searched the contracts for colour notes on items without tints; the hits left are not item tints (crystal_core has its colours in the model; the jars' fluid is drawn natively).
CONTRACT-CHECK (content-author) still lists, for what is named here: the cross plants, nitor, jar_of_essentia's icon (a special model), and, new from this ticket, the 6 faces of crystal_core, 'the model draws nothing there', which is what the ticket asks for. That last one is not literally in the ticket's exception (cross models, models with elements), so the conductor should accept it or not. The other lines (arcane_alembic, crucible, infernal_furnace, infusion_altar, multiblock 'Node Magnet', sounds scenario) are for things this ticket does not name.
MISSING: crystal cluster sound.

### 2026-12-28T17:25:44Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T17:27:18Z · @conductor

All its own lines done; what is left went to tc3-loose-7, tc3-crystal-sound and the contracts.

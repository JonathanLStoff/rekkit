---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:asset-smith
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: every one a model names and that is missing

`make check-mods MOD=thaumrust_3 COMPLETE=1` lists the textures that models name and that do not exist. Bring each from thaumcraft/resources/ of assets/direwolf20/mods/Thaumcraft.zip (the contract of the block or item, planning/mods/thaumrust_3.contract/<name>.json, gives the sheet and index) and map it in asset-map.json. When a model names a made-up texture where the right one exists under another name, leave the model and report it. Known:
- textures for the arcane pressure plate (ss_core.png #55, #56, #57) (thaumcraft-3-textures-20)
- slice ss_world.png#112 to textures/block/crystal_capacitor_all.png (thaumcraft-3-slice-2)
- texture block/flux_goo_all is missing (thaumcraft-3-texture-2)
- cut the infernal furnace textures from ss_core.png (thaumcraft-3-cut)
- slice the six crucible textures from ss_core.png (thaumcraft-3-slice)
- 28 block and item textures missing (infernal_furnace_*, empty_space_all, alumentum, iron_golem_guardian) (thaumcraft-3-28-2)
- textures still missing for other blocks and items (thaumcraft-3-textures-21)
- check-mods COMPLETE=1: textures still missing for arcane_pressure_plate, crucible, empty_space and infernal_furnace (check-mods-complete)
- Missing textures of other blocks and items: infernal_furnace, crucible, arcane_pressure_plate, empty_space, alumentum, iron_golem_guardian (missing-textures-other)
- warded_jar block model names a texture that does not exist (thaumcraft-3-warded-18)
- item textures alumentum.png and iron_golem_guardian.png are missing (thaumcraft-3-item-93)
 Detail of each: issues/<name>/item.md. Some may be done already by a later ticket: check first and say so in the report.
Done: COMPLETE=1 lists no missing texture that has an original.

## Comments

### 2026-12-28T06:35:19Z · @asset-smith

[asset-smith] done: Sliced and mapped 37 missing block textures from the original sheets. contract-check for asset-smith is clean. check-mods COMPLETE=1 still fails on 14 entries, only one of them a texture: warded_jar_all, a made-up name in the model (the original jar.png is already in the mod as block/jar).
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_pressure_plate_{all,1,2}.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/crucible_{top,bottom,side,item_top,inner,inner_bottom}.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/crystal_capacitor_all.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/flux_goo_all.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/empty_space_all.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infernal_furnace_{0-7,16-24,32-37,39,40}.png
TEXTURES: 37 block, 0 item, 0 gui. SOUNDS: 0. UNMAPPED: warded_jar_all (model names a made-up texture; model left alone as the ticket says). GENERATED: none. Already done before this ticket: item/alumentum.png (ss_world.png#208) and item/iron_golem_guardian.png (ss_core.png#220), both present and mapped. flux_goo_all is ss_world.png#15, not #14 as ticket thaumcraft-3-texture-2 says: the contract and BlockFluxGoo#a:55-57 both give 15. The falling goo entity's own renderer in the original was not checked. empty_space_all is ss_core.png#255, which is fully transparent in the original; its model has no elements and uses it only as the particle. Not looked at in game. The other 13 entries check-mods still lists are not textures: 11 models without a particle and 2 items in no creative tab. The slicing script is target/tc3_slice.py (scratch).

## Resolution

### 2026-12-28T06:35:19Z · @conductor

Sliced and mapped 37 missing block textures from the original sheets. contract-check for asset-smith is clean. check-mods COMPLETE=1 still fails on 14 entries, only one of them a texture: warded_jar_a

---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:bl-tex-ores
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: ores, goo and the single totem

From ss_world.png, in the order of the files: 16, 19, 17, 22, 15, 47. Bring them from thaumcraft/resources/ in the archive as the asset pipeline does and note the source of each. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Covers: air_infused_stone, fire_infused_stone, water_infused_stone, earth_infused_stone, vis_infused_stone, dull_infused_stone, cinnabar_ore, amber_bearing_stone, flux_goo, obsidian_totem
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/cinnabar_ore.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/amber_bearing_stone.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infused_stone.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infused_stone_overlay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/flux_goo.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_single.png

## Comments

### 2026-12-28T07:42:59Z · @asset-smith

[asset-smith] done: Sliced the six block textures (ss_world.png 16, 19, 17, 22, 15, 47) and recorded each in asset-map.json. The block models do not name these files yet.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/cinnabar_ore.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/amber_bearing_stone.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infused_stone.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infused_stone_overlay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/flux_goo.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_totem_single.png, mods/thaumrust_3/asset-map.json
TEXTURES: 6 block, 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none for this ticket. GENERATED: none. Each file was read back and equals its 16x16 tile of the already extracted assets/extracted/thaumrust_3/thaumcraft/resources/ss_world.png pixel for pixel, and was looked at. infused_stone_overlay is white on transparent and must be tinted per element (colours in the contract notes); flux_goo has alpha 183 throughout, so it needs a translucent render layer. Checks: contract-check OWNER=asset-smith exits 1 with 7 problems (magic_mirror x6, notes_parchment), and check-mods COMPLETE=1 exits 1 with 16 missing assets; both counts were the same before this work and none is about these blocks. That silence is not proof the blocks look right: the cinnabar, amber and infused stone models name <block>_all textures that do not exist, and check-mods does not list them (cause not looked into). Licence: spec section 10 question 1 is still open (a person must settle it before original art ships); all six entries have origin original. The flux_goo_all.png and obsidian_totem_side.png files, the same tiles as flux_goo.png and obsidian_totem_single.png, were already there and models use them, so they were left.

## Resolution

### 2026-12-28T07:42:59Z · @conductor

Sliced the six block textures (ss_world.png 16, 19, 17, 22, 15, 47) and recorded each in asset-map.json. The block models do not name these files yet.

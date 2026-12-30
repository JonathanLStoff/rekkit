---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:bl-tex-building
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: amber, warded blocks and arcane wood

From ss_world.png 32, 33, 34, 50; from ss_core.png 96 and 68. Bring them from thaumcraft/resources/ in the archive as the asset pipeline does and note the source of each. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Covers: black_warded_stone, red_warded_stone, green_warded_stone, brown_warded_stone, blue_warded_stone, purple_warded_stone, cyan_warded_stone, light_gray_warded_stone, gray_warded_stone, pink_warded_stone, lime_warded_stone, yellow_warded_stone, light_blue_warded_stone, magenta_warded_stone, orange_warded_stone, white_warded_stone, warded_glass, amber_block, amber_bricks, arcane_wood_block
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/amber_block.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/amber_bricks.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/warded_glass.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/warded_glass_frame.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/warded_stone.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_wood_block.png

## Comments

### 2026-12-28T05:42:27Z · @asset-smith

[asset-smith] done: Sliced the six amber, warded and arcane wood textures from the original sheets and recorded them in asset-map.json; the block models still name other files (follow_up).
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/amber_block.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/amber_bricks.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/warded_glass.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/warded_glass_frame.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/warded_stone.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_wood_block.png, mods/thaumrust_3/asset-map.json
TEXTURES: 6 block, 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none. GENERATED: none. Source: assets/direwolf20/mods/Thaumcraft.zip, thaumcraft/resources/. ss_world.png 32 amber_block, 33 amber_bricks, 34 warded_glass, 50 warded_glass_frame; ss_core.png 96 warded_stone (one untinted file for all 16 colours), 68 arcane_wood_block. Original pixels, origin 'original'. Partly transparent in the original: amber_block (alpha 219), amber_bricks (219-240), warded_glass (47), warded_glass_frame (0-122). Licence: spec section 10, question 1 is still open; a person must settle it before original art ships. CHECKS: contract-check OWNER=asset-smith passes, but it also passed before the files existed, so it proves nothing here. check-mods COMPLETE=1 exits 1 with 50 missing assets, none naming this ticket's blocks; it also did not report the <block>_all textures that their models name and that do not exist, so its silence is not proof either.

## Resolution

### 2026-12-28T05:42:27Z · @conductor

Sliced the six amber, warded and arcane wood textures from the original sheets and recorded them in asset-map.json; the block models still name other files (follow_up).

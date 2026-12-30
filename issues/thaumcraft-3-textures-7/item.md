---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:be2-tex-devices
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: levitator, markers and tables

From ss_core.png: 80, 81, 64, 65; table.png and restable.png whole. Bring them from thaumcraft/resources/ in the archive as the asset pipeline does and note the source of each. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Covers: arcane_levitator, table, research_table, white_marker, orange_marker, magenta_marker, light_blue_marker, yellow_marker, lime_marker, pink_marker, gray_marker, light_gray_marker, cyan_marker, purple_marker, blue_marker, brown_marker, green_marker, red_marker, black_marker
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_levitator_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_levitator_side.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/marker.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/marker_colour.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/table.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/restable.png

## Comments

### 2026-12-28T07:16:28Z · @asset-smith

[asset-smith] done: The six levitator, marker and table textures are in place from the original art and recorded in asset-map.json; the block models do not name most of them yet.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_levitator_top.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_levitator_side.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/marker.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/marker_colour.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/table.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/restable.png, mods/thaumrust_3/asset-map.json
STATUS: done
TEXTURES: 6 block, 0 item, 0 gui
SOUNDS: 0
UNMAPPED: none
GENERATED: none, all original pixels

Sources (thaumcraft/resources/): ss_core.png#80 arcane_levitator_top, #81 arcane_levitator_side, #64 marker, #65 marker_colour (tint with the marker colour over the untinted marker.png); table.png (64x32) and restable.png (128x64) copied whole. The slices were compared with the sheet's pixels after saving.

Checks: both make targets still exit with an error, and neither names a block of this ticket. That silence proves little: check-mods COMPLETE=1 appears to cover registered blocks only, and it did not report textures these models name that do not exist (see the follow_ups). contract-check OWNER=asset-smith: 7 problems, magic_mirror (6) and notes_parchment (1). check-mods COMPLETE=1: 15 missing: 11 particle textures (arcane_pressure_plate_pressed, tallow_candle_drips_*), warded_jar_all.png, and 3 creative tab entries (magic_mirror, essentia_phial, wisp_essence).

Licence: the spec's open question 1 stands: a person must settle it before the original art ships. All six are marked origin original.

## Resolution

### 2026-12-28T07:16:28Z · @conductor

The six levitator, marker and table textures are in place from the original art and recorded in asset-map.json; the block models do not name most of them yet.

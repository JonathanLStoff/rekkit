---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:bl-tex-plants
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: plants and candles

From ss_world.png 64, 65, 66, 67; from ss_core.png 67 and 66. Bring them from thaumcraft/resources/ in the archive as the asset pipeline does and note the source of each. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Covers: greatwood_sapling, silverwood_sapling, shimmerleaf, cinderpearl, tallow_candle, orange_tallow_candle, magenta_tallow_candle, light_blue_tallow_candle, yellow_tallow_candle, lime_tallow_candle, pink_tallow_candle, gray_tallow_candle, light_gray_tallow_candle, cyan_tallow_candle, purple_tallow_candle, blue_tallow_candle, brown_tallow_candle, green_tallow_candle, red_tallow_candle, black_tallow_candle
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_sapling.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_sapling.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/shimmerleaf.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/cinderpearl.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/tallow_candle.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/tallow_candle_wick.png

## Comments

### 2026-12-28T05:35:17Z · @asset-smith

[asset-smith] done: The six plant and candle textures are sliced from the original sheets and recorded in asset-map.json, but the placeholder models name other files (<name>_all), so they are not drawn until the models are changed.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/greatwood_sapling.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/silverwood_sapling.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/shimmerleaf.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/cinderpearl.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/tallow_candle.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/tallow_candle_wick.png, mods/thaumrust_3/asset-map.json
TEXTURES: 6 block, 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none. GENERATED: none.
Sources: ss_world.png 64 greatwood_sapling, 65 silverwood_sapling, 66 shimmerleaf, 67 cinderpearl; ss_core.png 67 tallow_candle (body, to be tinted), 66 tallow_candle_wick (untinted). Each PNG was read back and equals its sprite pixel for pixel; the slicer also reproduced the existing greatwood_log.png (ss_world 96).
Checks: contract-check OWNER=asset-smith passes. check-mods COMPLETE=1 fails with 40 gaps, none for these blocks. Neither result proves anything about these textures: the 20 blocks have no file in data/thaumrust_3/horizon/block/ yet, so the checks do not look at them. Once they are registered, check-mods will report the <name>_all textures their models name now, unless the models are changed first (first follow_up).
I did not add <name>_all copies: the ticket lists these six files, and 16 identical untinted candle copies would still not show the colours.
Licence: the spec's open question 1 still stands; a person must settle it before original art ships.

## Resolution

### 2026-12-28T05:35:17Z · @conductor

The six plant and candle textures are sliced from the original sheets and recorded in asset-map.json, but the placeholder models name other files (<name>_all), so they are not drawn until the models a

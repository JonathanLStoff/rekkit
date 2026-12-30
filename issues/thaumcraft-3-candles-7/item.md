---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-content-candles1
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-candles', '@thaumcraft-3-candles-2', '@thaumcraft-3-textures-11', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Candles 1 of 3: content

Blockstate, block model, item model and loot table of each covered block (same names, beside the listed blockstates). Write the shared parent models first: body in the colour of the candle, plain wick, and a few variants of the drips picked by position. Light 14, no collision, the small outline. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: tallow_candle, orange_tallow_candle, magenta_tallow_candle, light_blue_tallow_candle, yellow_tallow_candle, lime_tallow_candle
Read first: spec Tallow candles
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/orange_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/magenta_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/light_blue_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/yellow_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/lime_tallow_candle.json

## Comments

### 2026-12-28T05:38:59Z · @content-author

[content-author] done: Six tallow candles have shared body/wick/drip models, blockstates, tinted items and block data; check-mods passes. 36 contract-check face lines remain because the checker cannot find ss_core.png, and the world colour needs a native tint hook.
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_plain.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_1a.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_1b.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_2a.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_2b.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_3a.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_3b.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_4a.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_4b.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_5a.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_5b.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/orange_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/orange_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/orange_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/orange_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/magenta_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/magenta_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/magenta_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/magenta_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/light_blue_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/light_blue_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/light_blue_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_blue_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/yellow_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/yellow_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/yellow_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/yellow_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/lime_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/lime_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/lime_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/lime_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done
COUNTS: 6 blocks, 6 items (block items), 0 new recipes, loot tables 6 and lang keys 6 (already generated, kept)
CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check is NOT clean for these six: 36 lines (6 faces x 6 candles), all "no thaumcraft/resources/ss_core.png in the archives of asset-map.json". No shape, facing or model line is left. 38 more lines of the same kind are on other blocks. Until that is fixed the checker cannot compare the faces; I compared by script: tallow_candle.png and tallow_candle_wick.png equal ss_core.png #67 and #66 in assets/direwolf20/mods/Thaumcraft.zip pixel for pixel.
MISSING: none of the content. In the world the body has no colour until native code registers the block tints (follow_up).
NOT TESTED: nothing was seen in game and no scenario was played.
FOR CANDLES 2 AND 3: models/block/tallow_candle_plain.json is body + wick (the item's model; body tintindex 0, wick untinted). tallow_candle_drips_1a..5b are ten variants, two for each of 1-5 drips, positions from the Java's Random for small seeds. Copy lime_tallow_candle's four files (blockstate, block model, items, horizon/block) and change the id and the item's tint constant (signed ARGB). Then run content-gen for the creative tab. The parent must be minecraft:block/cube: the checker calls a model with parent block/block unknown.
DIFFERENCES FROM THE JAVA: the drip variant is the engine's pick by position, not Random(x + y*z), so a given position does not show the same drips as the original. Two drips on the same spot are drawn once, the taller, to avoid z-fighting.
CHOICES: template minecraft:glass with empty collision, as arcane_pressure_plate; wool sounds, reading the obfuscated step sound k as cloth.

## Resolution

### 2026-12-28T05:38:59Z · @conductor

Six tallow candles have shared body/wick/drip models, blockstates, tinted items and block data; check-mods passes. 36 contract-check face lines remain because the checker cannot find ss_core.png, and

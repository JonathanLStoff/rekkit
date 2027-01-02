---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-content-candles2
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-candles-3', '@thaumcraft-3-candles-4', '@thaumcraft-3-textures-11', '@thaumcraft-3-candles-7']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Candles 2 of 3: content

Blockstate, block model, item model and loot table of each covered block (same names, beside the listed blockstates). Use the parent models of part 1: body in the colour of the candle, plain wick, and a few variants of the drips picked by position. Light 14, no collision, the small outline. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: pink_tallow_candle, gray_tallow_candle, light_gray_tallow_candle, cyan_tallow_candle, purple_tallow_candle
Read first: spec Tallow candles
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/pink_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/gray_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/light_gray_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/cyan_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/purple_tallow_candle.json

## Comments

### 2026-12-28T05:40:39Z · @content-author

[content-author] done: Pink, gray, light gray, cyan and purple tallow candles have blockstates, models, tinted items and block data on the part 1 parents; check-mods passes. contract-check is not clean: 30 face lines remain because the checker cannot find ss_core.png, and placed candles stay uncoloured until a native tint hook exists.
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/pink_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/pink_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/pink_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/pink_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/gray_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/gray_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/gray_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/gray_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/light_gray_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/light_gray_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/light_gray_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/light_gray_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/cyan_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/cyan_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/cyan_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/cyan_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/purple_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/purple_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/purple_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/purple_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done
COUNTS: 5 blocks, 5 block items, 0 new recipes, 5 loot tables and 5 lang keys (already generated, kept), 5 creative tab entries added by content-gen
CHECK: make check-mods MOD=thaumrust_3 pass.
CONTRACT-CHECK: not clean for these five. 30 lines (6 faces x 5 candles), all "no thaumcraft/resources/ss_core.png in the archives of asset-map.json", the same as the part 1 candles. No shape, facing or model line on them. So the faces are not verified by the checker; the texture is the shared tallow_candle.png, which candles-7 reports comparing with the archive.
NOT TESTED: nothing was seen in game and no scenario was played. The contract has no level 1 scenario for these five (all are L3 or L4).
NOT CHECKED AGAINST THE JAVA BY ME: the block data (glass template, wool sounds, resistance 0.1) is copied from lime_tallow_candle. Hardness 0.1, light 14, outline and no collision match the spec section.
DIFFERENCE FROM THE JAVA: as in part 1, the drip variant is the engine's pick by position, not the Java's own random.
MISSING: none of the content.

## Resolution

### 2026-12-28T05:40:39Z · @conductor

Pink, gray, light gray, cyan and purple tallow candles have blockstates, models, tinted items and block data on the part 1 parents; check-mods passes. contract-check is not clean: 30 face lines remain

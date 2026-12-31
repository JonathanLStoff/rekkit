---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-content-candles3
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-candles-5', '@thaumcraft-3-candles-6', '@thaumcraft-3-textures-11', '@thaumcraft-3-candles-8']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Candles 3 of 3: content

Blockstate, block model, item model and loot table of each covered block (same names, beside the listed blockstates). Use the parent models of part 1: body in the colour of the candle, plain wick, and a few variants of the drips picked by position. Light 14, no collision, the small outline. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: blue_tallow_candle, brown_tallow_candle, green_tallow_candle, red_tallow_candle, black_tallow_candle
Read first: spec Tallow candles
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/blue_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/brown_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/green_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/red_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/black_tallow_candle.json

## Comments

### 2026-12-28T05:42:10Z · @content-author

[content-author] done: Blue, brown, green, red and black tallow candles have blockstates, models, tinted items, block data and creative tab entries; check-mods passes. contract-check is not clean: 30 face lines remain because the checker cannot find ss_core.png, and placed candles stay uncoloured until the native tint is registered.
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/blue_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/blue_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/blue_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/blue_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/brown_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/brown_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/brown_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/brown_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/green_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/green_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/green_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/green_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/red_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/red_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/red_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/red_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/black_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/black_tallow_candle.json, mods/thaumrust_3/content/assets/thaumrust_3/items/black_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/black_tallow_candle.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done
COUNTS: 5 blocks, 5 block items, 0 new recipes, 5 loot tables and 5 lang keys (already generated, kept), 5 creative tab entries added by content-gen
CHECK: make check-mods MOD=thaumrust_3 pass
CONTRACT-CHECK: not clean. 30 lines on these five (6 faces x 5), all "no thaumcraft/resources/ss_core.png in the archives of asset-map.json", as on the earlier candles, so the checker has not verified the faces. No shape, facing or model line on them. The other content-author lines are on other tickets' blocks.
NOT TESTED: nothing was seen in game and no scenario was played. The contract has no level 1 scenario for these five (all are L3 or L4).
NOT CHECKED AGAINST THE JAVA BY ME: the block data is copied from cyan_tallow_candle (glass template, wool sounds, resistance 0.1). Hardness 0.1, light 14, outline and no collision match the spec section.
DIFFERENCE FROM THE JAVA: as in part 1, the drip variant is the engine's pick by position, not the Java's own random.
ALREADY TRACKED, not repeated as follow_ups: placed candles are drawn uncoloured until block tint sources are registered (thaumcraft-3-register-2 and -3). src/tallow_candle.rs is still an empty stub.
MISSING: none of the content.

## Resolution

### 2026-12-28T05:42:10Z · @conductor

Blue, brown, green, red and black tallow candles have blockstates, models, tinted items, block data and creative tab entries; check-mods passes. contract-check is not clean: 30 face lines remain becau

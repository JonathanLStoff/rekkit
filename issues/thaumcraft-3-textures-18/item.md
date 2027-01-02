---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:o1-tex-animated
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
blocked_by: ['@thaumcraft-3-textures-11', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-9']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: animated sprites

Make strips with .mcmeta for the six sprites of the section: three from the at_*.png frames, three by running the original's formula for a looping set of frames. Name in the report the block and item textures that must use them. Done: strips load and loop without a jump. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Read first: spec Animated sprites
Java: FXAnimatedTexture:20-72, FXAnimatedPotion:29-123, FXAnimatedInfusedOre:32-129, FXAnimatedLava:28-104
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/

## Comments

### 2026-12-28T15:17:05Z · @asset-smith

[asset-smith] done: Six animated strips with .mcmeta made in textures/animated/: three copied from the at_*.png frames, three baked from the original's formulas as 128-frame loops. No model uses them yet (follow-ups).
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/flux_goo.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/flux_goo.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/thaumometer_needle.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/thaumometer_needle.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/tallow_candle.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/tallow_candle.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/essentia_phial_overlay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/essentia_phial_overlay.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/infused_stone_overlay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/infused_stone_overlay.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/jar_liquid.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/jar_liquid.png.mcmeta, mods/thaumrust_3/art/textures/animated/bake.py, mods/thaumrust_3/asset-map.json
STATUS: done
TEXTURES: 4 block, 2 item, 0 gui
SOUNDS: 0
UNMAPPED: none
GENERATED: essentia_phial_overlay, infused_stone_overlay, jar_liquid (128 frames, 1 tick each; art/textures/animated/bake.py rebuilds all six). For a person to review.

WHICH TEXTURE USES WHICH STRIP (thaumrust_3:animated/<name>):
- flux_goo (60 frames, 1 tick) -> block/flux_goo and block/flux_goo_all
- tallow_candle (8 frames, 2 ticks) -> block/tallow_candle, all 16 candles
- infused_stone_overlay -> block/infused_stone_overlay, tinted, all six infused stones
- jar_liquid -> the liquid in a filled essentia jar, tinted by aspect (TileJarRenderer#renderLiquid draws ss_world 18); no still texture exists for it
- thaumometer_needle (10 frames, 1 tick) -> item/thaumometer_needle, layer1 of item/thaumometer
- essentia_phial_overlay -> item/essentia_phial_overlay, layer1 of item/essentia_phial, tinted by aspect; its lit pixels have alpha 127 as in the original

LOOPING: the random numbers repeat every 128 ticks and the simulation is run until its state repeats, so the seam is an ordinary step. Mean change per channel, last to first frame against the average step: phial 2.41/2.36, infused 0.32/0.33, jar 1.32/1.17, flux goo 0.97/1.20, candle 0.52/0.59, needle 0.16/0.28. For the two lava-type strips, random tables under which a pixel would gain heat for ever are redrawn.

CHECKED: each strip is 16 px wide with a whole number of frames and a valid .mcmeta. NOT CHECKED: loading in the running game, as no model names the strips yet.

CHECKS: both commands exit with errors, none naming a file of this ticket. contract-check: 7 problems (magic_mirror x6, notes_parchment screen). check-mods COMPLETE=1: 14 missing (listed in the follow-ups).

## Resolution

### 2026-12-28T15:17:05Z · @conductor

Six animated strips with .mcmeta made in textures/animated/: three copied from the at_*.png frames, three baked from the original's formulas as 128-frame loops. No model uses them yet (follow-ups).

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
- role:asset-smith
- ticket
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: animated strips, jar liquid and beam textures in place

Textures, .mcmeta and the models that name them; a line of Rust that names a texture path may be changed too. Do these:
- use the animated strips for flux goo, tallow candles, infused stones, the Thaumometer needle and the essentia phial (thaumcraft-3-use-10)
- install jar_liquid.png and its .mcmeta in textures/block (thaumcraft-3-install)
- beam2.png is missing from textures/block (thaumcraft-3-beam2)
- draw the essentia jar's liquid with animated/jar_liquid (thaumcraft-3-draw-8)
- particle texture missing in arcane_pressure_plate_pressed and tallow_candle_drips_1a to 5b models (thaumcraft-3-particle-3)
- textures/block/nitor_all.png is missing (thaumcraft-3-textures-28)
Detail of each: issues/<name>/item.md. Some may be done already: check first.
Done: `make check-mods MOD=thaumrust_3 COMPLETE=1` names none of these; `cargo test --locked` passes in hooks/.

## Comments

### 2026-12-28T17:18:58Z · @asset-smith

[asset-smith] partial: All six art items are in place and check-mods names none of them. Not fully done: cargo test has 1 failure (hilltop loot rolls, not touched here), and contract-check gains 102 lines until 17 contract files name the animated strips.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/art/textures/animated/bake.py, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/flux_goo_all.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/flux_goo_all.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/tallow_candle.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/tallow_candle.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infused_stone_overlay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infused_stone_overlay.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/jar_liquid.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/jar_liquid.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/beam2.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/nitor_all.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/flux_goo.png (removed: unused duplicate of flux_goo_all), mods/thaumrust_3/content/assets/thaumrust_3/textures/item/thaumometer_needle.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/thaumometer_needle.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/essentia_phial_overlay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/essentia_phial_overlay.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/animated/ (removed: its six strips moved to block/ and item/), mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_pressure_plate_pressed.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_{1..5}{a,b}.json (10 files)
TEXTURES: 6 block, 2 item, 0 gui. SOUNDS: 0. UNMAPPED: none. GENERATED (moved, made earlier by bake.py from the original's formulas): block/infused_stone_overlay, block/jar_liquid, item/essentia_phial_overlay.

Strips now lie at the paths the models and render_essentia.rs already name, so no model reference and no Rust changed. The candle, goo, needle and beam2 textures were compared with the original files: same pixels. at_thaumometer.png is interlaced, which contract-check cannot read, so bake.py re-encodes the original strips instead of copying them.

CHECKS. check-mods COMPLETE=1 still exits 1, only for essentia_phial and wisp_essence missing from the creative tab (there before). cargo test --locked: 399 passed, 1 failed (follow-up). contract-check for asset-smith: 109 lines, 7 there before (magic_mirror 6, notes_parchment 1) and 102 new because 16 candles and flux_goo are compared with the still sprites. With those 17 files corrected in a scratch copy (target/ct), only the 7 old lines remain.

Not seen in the game: nothing was run live. FOR REVIEW: block/nitor_all.png is ss_core.png#161 as the contract says, but that sprite is a magenta placeholder tile. Only the particle slot of the nitor model uses it; I did not check whether the original shows it when a nitor breaks.

### 2026-12-28T17:23:17Z · @asset-smith

[asset-smith] partial: All six art items are in place and check-mods names none of them. Still open, both outside asset-smith's paths: cargo test has 1 failure (a hilltop loot test that reads the wrong pool), and contract-check has 102 lines until 17 contract files name the animated strips.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/art/textures/animated/bake.py, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/flux_goo_all.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/flux_goo_all.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/tallow_candle.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/tallow_candle.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infused_stone_overlay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/infused_stone_overlay.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/jar_liquid.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/jar_liquid.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/beam2.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/nitor_all.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/thaumometer_needle.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/thaumometer_needle.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/essentia_phial_overlay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/essentia_phial_overlay.png.mcmeta, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_pressure_plate_pressed.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_1a.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_1b.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_2a.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_2b.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_3a.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_3b.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_4a.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_4b.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_5a.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/tallow_candle_drips_5b.json
This run changed no mod files: it re-checked the earlier agent's work, and the files listed are that agent's.
TEXTURES: 6 block, 2 item, 0 gui. SOUNDS: 0. UNMAPPED: none.
GENERATED (by bake.py from the original's formulas, for a person to review): block/infused_stone_overlay, block/jar_liquid, item/essentia_phial_overlay.
Checked this run: the textures and .mcmeta files exist; textures/animated is gone and no model names it; the pressed plate and candle drip models all have a particle; render_essentia.rs names block/jar_liquid.
check-mods COMPLETE=1 exits 1 only for essentia_phial and wisp_essence missing from the creative tab (not in this ticket).
cargo test --locked: 411 passed, 1 failed (hilltop.rs:438).
contract-check OWNER=asset-smith: 109 lines. 102 are the tallow candles and flux_goo, compared with the still sprites; 7 are not in this ticket (magic_mirror 6, notes_parchment 1). The earlier agent reported that with the 17 files corrected in a scratch copy only those 7 remain; not repeated this run.
Not seen in the game.
FOR REVIEW: block/nitor_all.png is ss_core.png#161 as the contract says, but the earlier agent found that sprite is a magenta placeholder tile. Only the model's particle uses it. Whether the original shows it is not checked.

### 2026-12-28T17:23:17Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T17:27:18Z · @conductor

All its own lines done; what is left went to tc3-loose-7, tc3-crystal-sound and the contracts.

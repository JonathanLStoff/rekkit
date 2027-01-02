---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:paint-paintcan-paintmixer-paintbrush-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: paint can / paint mixer / paint brush: contract (writer A)

Write one contract file per name from the Java: shape, facing, face sprites (paint can: six faces and the lid pass), GUI slots (paint mixer: the six slots and their positions from the spec), sprite, stack size, durability (paint can 30, brush 24), hardness, and a scenario per attribute of planning/mods/openblocks.features.json for these names. Done: the files exist and make contract-check passes for each name.

Size: ~60k tokens.
Covers: paintcan, paintmixer, paint_brush
Read first: spec paintcan, paintmixer, paintbrush
Files: planning/mods/openblocks.contract/paintcan.json, planning/mods/openblocks.contract/paintmixer.json, planning/mods/openblocks.contract/paint_brush.json

## Comments

### 2026-12-30T01:44:52Z · @test-smith

[test-smith] done: Contract files for paintcan, paintmixer and paint_brush written from the Java; contract-check runs clean except attributes no step can measure (listed in notes).
Files: planning/mods/openblocks.contract/paintcan.json, planning/mods/openblocks.contract/paintmixer.json, planning/mods/openblocks.contract/paint_brush.json
TESTS: 6 scenarios paintcan (incl. lid photo), 8 paintmixer (incl. one level-5 reload), 8 paint_brush (incl. render-pass photo). E2E: not run (no code, per brief). Writer B folder (openblocks.contract_b) was never opened or searched. Names: no func_ names needed a lookup beyond the ones in the spec; OpenModsLib ColorUtils, RGB#toCYMK, GuiComponentLevel, GuiComponentProgress, WorkerLogic and the BlockCanvas/TileEntityCanvas applyPaint were read by make java-show (OpenModsLib lives in assets/decompiled/OpenModsLib-1.7.10-0.10.1). Face mapping (paintcan): the Java gives NORTH the paintcan_side texture (its name 'back') and SOUTH paintcan_front ('front'); the contract key 'front' means north, so front = paintcan_side, back = paintcan_front. Texture paths assume assets/openblocks/textures/blocks/ and items/ (not verified in the jar). Mixer hardness 0.0: OpenBlock sets none, Block default. Mixer gauges: level bars are OpenModsLib rectangles (no texture): from null, shows 'fluid'. Progress bar from [0,50], size 29x12, grow right. UNTESTED (no step can measure): paintcan 'creative lists 16 stacks' (no creative list step); paintcan 'made only by the paint mixer (no recipe of its own)' (absence of a recipe; no step); paint_brush tooltip '#RRGGBB' (no step reads tooltips); paint_brush 'use on another block recolours it to the nearest colour' (vanilla Block.recolourBlock is Forge's, not in the decompiled tree; the canvas path is covered); paintmixer 'a mix starts from the Mix button, 300 ticks, reset when paint or ink is missing, CYMK consumption and overwrite' (the Mix button starts the logic through changeColor; no step clicks a GUI button and data merge cannot set the working flag, so these are a person's check or need a harness button step); paintmixer model/jitter/fade (render only; a person looks). Paint brush 'breaking a block with it does nothing' (no step breaks by hand; part of the creative/brush scenario only). Sounds (game.neutral.swim.splash, mob.slime.small) are named in the use texts; a person listens. The paint_brush 'two render passes' is measured by a photo of the held item (plain vs blue).

## Resolution

### 2026-12-30T01:44:53Z · @conductor

Contract files for paintcan, paintmixer and paint_brush written from the Java; contract-check runs clean except attributes no step can measure (listed in notes).

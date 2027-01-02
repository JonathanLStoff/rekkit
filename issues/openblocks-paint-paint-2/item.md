---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:paint-paintcan-paintmixer-paintbrush-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: paint can / paint mixer / paint brush: contract (writer B)

Write one contract file per name from the Java, independently: shape, facing, face sprites (paint can: six faces and the lid pass), GUI slots (paint mixer: the six slots and their positions from the spec), sprite, stack size, durability (paint can 30, brush 24), hardness, and a scenario per attribute of planning/mods/openblocks.features.json for these names. Done: the files exist and make contract-check passes for each name.

Size: ~60k tokens.
Covers: paintcan, paintmixer, paint_brush
Read first: spec paintcan, paintmixer, paintbrush
Files: planning/mods/openblocks.contract_b/paintcan.json, planning/mods/openblocks.contract_b/paintmixer.json, planning/mods/openblocks.contract_b/paint_brush.json

## Comments

### 2026-12-30T01:46:23Z · @test-smith

[test-smith] done: Writer B contract files for paintcan, paintmixer and paint_brush written; check_b.py leaves only untestable attributes (named in notes) and the outline's duplicate id flag.
Files: planning/mods/openblocks.contract_b/paintcan.json, planning/mods/openblocks.contract_b/paintmixer.json, planning/mods/openblocks.contract_b/paint_brush.json
TESTS: 28 scenarios added (paintcan 6, paintmixer 12, paint_brush 10); pass/fail not run (writer B builds and plays nothing). E2E: not run (dry-run skipped: writer B is not allowed to run e2e targets; no harness run). UNTESTED (no step can measure it): paintcan 'model is a can' (colours of faces, only a photo could show it); paintcan 'creative lists 16 stacks' (no step reads the creative tab); paintcan 'made only by the paint mixer' (absence of a recipe is not measurable); paintmixer 'a mix starts from the GUI's Mix button and runs 300 ticks; a missing paint input or missing ink resets the progress' and 'on finish ... overwritten with a full can' (the run starts only from the RPC changeColor behind the Mix button, WorkerLogic.isWorking is not saved and no step presses a GUI button or sets it; progress can be set by data merge and photographed, which is what the progress gauge scenario does, but it covers none of the mix attributes); paintmixer 'model draws seven boxes ... jitters and fades' (render only); paintmixer milk 'shows white' is only the canColor field, not saved by the writeToNBT list I could find, so only the colour-picker half is tested; magenta, yellow and black level gauges have no photo scenario of their own (same component as cyan); paint_brush 'two render passes' (only a photo of the held item shows it); paint_brush 'tooltip shows the colour as #RRGGBB' (no step reads tooltips); paint_brush 'optional loot ... paintBrushLoot' (setting off by default, needs the settings key and many chest rolls; not written); paint_brush Unbreaking respected (needs an enchantment on the brush; not written); paint_brush recolour of a non-canvas block to the nearest of 16 colours: only the no-change case (stone) is tested, the Forge recolourBlock of vanilla blocks is not in the decompile; the brush's creative tab. Sounds (game.neutral.swim.splash, mob.slime.small) are named in the use texts; no step hears them. Harness-measured facts not written as scenarios: shape of each block (level 1 by the harness), hardness 0.0 of the can (in its L1 covers text, no step times a break in survival). DECISIONS: the mixer's reserved slot test uses a vanilla item replace on container.1, which may ignore the slot filter; if it passes on a wrong port, check that first. Level gauges have shows 'fluid' and from null (a solid colour fill, not a sheet cell); the swatch colours are in the java text (0xFF4B9FC1 cyan, 0xFFDB7AD5 magenta, 0xFFE7E72A yellow, 0xFF000000 black, grey background 0xFF888888). The progress gauge's from [0,50] is a cell of openmodslib/textures/gui/components.png, not of the block's own sheet. The paint can item has no sprite of its own (3D, ItemRendererPaintCan): sprite names the lid texture. Paint brush breaking: Item.onBlockStartBreak returns false, which in Forge lets the normal break go on, so the scenario expects the stone to break and drop cobblestone; the outline's 'does nothing' is read that way. Names: planning/mods/openblocks.names.md was checked for every func_ name used (Forge setters and the ItemStack methods); none was missing. Canvas data name baseColors (TileEntityCanvas.applyPaint) is used in the brush scenarios; the canvas contract (bead 2) has to agree on that name. I did not open planning/mods/openblocks.contract/; the checker's messages name that folder's paths but I did not read them.

## Resolution

### 2026-12-30T01:46:24Z · @conductor

Writer B contract files for paintcan, paintmixer and paint_brush written; check_b.py leaves only untestable attributes (named in notes) and the outline's duplicate id flag.

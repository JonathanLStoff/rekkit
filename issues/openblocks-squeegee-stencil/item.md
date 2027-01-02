---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:paint-squeegee-stencil-drawingtable-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: squeegee / stencil / drawing table: contract (writer A)

Write one contract file per name from the Java: shape, facing (drawing table: four directions), face sprites (drawing table: top and front, the others the default icon), GUI slots (drawing table: one slot at 80, 34), sprite, stack size (squeegee 64, stencil 64), hardness, and a scenario per attribute of planning/mods/openblocks.features.json for these names. Done: the files exist and make contract-check passes for each name.

Size: ~60k tokens.
Covers: squeegee, stencil, drawingtable
Read first: spec squeegee, stencil, drawingtable
Files: planning/mods/openblocks.contract/squeegee.json, planning/mods/openblocks.contract/stencil.json, planning/mods/openblocks.contract/drawingtable.json

## Comments

### 2026-12-30T01:52:19Z · @test-smith

[test-smith] done: Writer A: contract files for squeegee, stencil and drawingtable written from the Java; contract-check shows no scenario problem for these names. Three drawing-table GUI attributes (Draw button, left/right buttons) have no step that can click a GUI button, so they stay untested by design.
Files: planning/mods/openblocks.contract/squeegee.json, planning/mods/openblocks.contract/stencil.json, planning/mods/openblocks.contract/drawingtable.json
Checks: make contract-check MOD=openblocks VERBOSE=1 filtered to openblocks:(squeegee|stencil|drawingtable): shows only 'missing -> content-author in the contract, not in the port' (normal, no code yet) and three drawingtable attributes with no scenario. Writer B's folder was never opened or searched. Java read: ItemSqueegee#func_77648_a, ItemStencil (func_77617_a, func_150895_a, func_77648_a), BlockDrawingTable:13-34, ContainerDrawingTable:8-14, TileEntityDrawingTable:20-26 and #craft, GuiDrawingTable:18-71, TileEntityCanvas#removePaint, MetasGeneric:115-133 (unprepared_stencil, sketching_pencil), OpenModsLib PaintUtils (allowed list and isAllowedToReplace). Obfuscated names: none needed beyond the names file (func_77648_a, func_77617_a, func_150895_a, func_149651_a, field_151575_d, field_151121_aF checked via the names file, field_150346_d etc.).

UNTESTED (no step can click a GUI button; a person checks them): drawingtable 'the Draw button turns the slot's unprepared stencil into a stencil of the chosen pattern, same count, pattern as damage'; 'with an empty or non-stencil slot the Draw button does nothing'; 'the GUI's left and right buttons step the pattern through the 15 stencils, wrapping at both ends'. Their logic is in the notes of the drawingtable file.
Partly covered: stencil 'L1 ... the creative list shows 15 stacks' (creative list not reachable; damage 0 and 14 tested); stencil 'icon is the pattern's cover' (icon pixels are the contract-check's sprite; only the out-of-range bounds are tested); stencil L4 'not crafted' and 'optional loot (stencilLoot, off by default)' (no recipe search, and loot is a chance test; only the canvas drop is tested); squeegee L1 'no metadata' (not observable; stack size 64 tested); squeegee sound openblocks:squeegee.use (a person listens); the drawingtable material 'wood' (no step reads the material; the hardness 1.0 and the textures are the contract check's); drawingtable 'placeable in four directions' is tested with setblock and a player placement.
A level-5 scenario (reload_chunk) for drawingtable keeps the slot's unprepared stencil; it is written at level 5 with the L3 slot attribute as its cover, since the outline has no persistence attribute.
Outline nuance (not an error): stencil L3 'use on a non-canvas block returns false' holds for blocks PaintUtils does not allow (bedrock tested); an allowed block (stone, planks, dirt, glass, logs) is first turned into a canvas by replaceBlock and then covered. Tested by a stone scenario in stencil.json.
Item ids used that are not yet in any contract I could see: openblocks:unprepared_stencil and openblocks:sketching_pencil (MetasGeneric names unprepared_stencil and sketching_pencil, lang item.openblocks.unprepared_stencil). The writer of those items must use the same ids.
Not run: cargo test, e2e (test-writer mode: build nothing, run no game).

## Resolution

### 2026-12-30T01:52:20Z · @conductor

Writer A: contract files for squeegee, stencil and drawingtable written from the Java; contract-check shows no scenario problem for these names. Three drawing-table GUI attributes (Draw button, left/r

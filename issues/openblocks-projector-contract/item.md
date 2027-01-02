---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:maps-projector-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: projector: contract (writer A)

Write the contract for projector from the Java: half-height box, faces and their sprites, not opaque, render passes, hardness 1.0, stone step, light by the active bit, the one-slot GUI (the slot at (79,130), its one item, the screen 176 x 234), drop of the slot's item, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the file exists and make contract-check passes for projector.

Size: ~60k tokens.
Covers: projector
Read first: spec projector (block), projector (tile entity)
Java: BlockProjector, TileEntityProjector
Files: planning/mods/openblocks.contract/projector.json

## Comments

### 2026-12-30T01:54:05Z · @test-smith

[test-smith] done: Writer A: planning/mods/openblocks.contract/projector.json written from BlockProjector, TileEntityProjector, ContainerProjector, GuiProjector and Config; contract-check shows no scenario problem except the light attribute, which no step can read and whose outline text is wrong about litWhenDisplayingMap.
Files: planning/mods/openblocks.contract/projector.json
Checks: make contract-check MOD=openblocks VERBOSE=1 filtered to openblocks:projector: shows only 'missing -> content-author in the contract, not in the port' (normal) and one attribute with no scenario: the light attribute. Writer B's folder was never opened or searched.

Written from the Java: shape [0,0,0,16,8,16] (setBlockBounds 0,0,0 to 1,0.5,1, BlockProjector.java:27); facing none (no onBlockPlacedBy, meta bit 0 only); hardness 1.0 (OpenBlock default, not set in the class); faces north/south/east/west stone_slab_side and top/bottom stone_slab_top (func_149651_a lines 52-60), written as side/top/bottom; the cone openblocks:projector_cone is named as an extra faces key 'cone' (the check accepted it; the grid variant depends on Config.renderHoloGrid, not checked). GUI 176 x 234, title '' (GuiProjector.java:42 passes an empty string), one slot at (79, 130) (ContainerProjector.java:13), player inventory at (8, 152), gauges [] (the GUI draws the map view and two rotate buttons, no bar). energy null. Energy and redstone: none.

Vanilla texture names: the stone slab textures are vanilla in 1.7 (no copy in the mod jar); the contract uses the modern names minecraft:block/smooth_stone_slab_side and minecraft:block/smooth_stone_slab_top, which the port's 26.4.1 would have. If the port's name differs, the pixel check will say so.

Scenarios (level, covers): placement by setblock and by a player onto a stone top (L1 placement and the L1 textures text, the textures only by the pixel check); active bit by a height map in the slot and by an empty map upgraded in the slot (L3 active bit); screen opens on right click, slot refuses stone and takes a height map (L3 screen); breaking drops the height map (L3 drop); level 5 reload keeps the map and the active bit (covers the screen attribute, since the outline has no persistence attribute).

UNTESTED: 'light 10 (projectorLightLevelValue) when active ... 0 otherwise': no step reads a block's light level (planning/harness.md has no light step; checked by grep). Expected values: 10 when the active bit is set, 0 when not (Config.projectorLightLevelValue = 10, Config.java:303). Left as a blocker until a step can read light: this is a harness wish, not a follow-up. Also not testable by a step: 'not opaque, not a cube' (shape and render checks only); 'custom render in passes 0 and 1' (render code); hardness 1.0 and stone step sound (no step times a break or hears a sound); 'no redstone, no sounds, no particles' (sound and particle checks have no step); the rotate buttons (clicks are a person's check); the cone and the map view (drawn by code, a person's check); creative tab (not reachable by a step).

Not run: cargo test, e2e (test-writer mode).

## Resolution

### 2026-12-30T01:54:05Z · @conductor

Writer A: planning/mods/openblocks.contract/projector.json written from BlockProjector, TileEntityProjector, ContainerProjector, GuiProjector and Config; contract-check shows no scenario problem excep

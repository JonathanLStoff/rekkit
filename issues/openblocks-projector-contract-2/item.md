---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:maps-projector-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: projector: contract (writer B)

Write the contract for projector from the Java, independently of writer A: the same attributes (shape, faces, light, slot, drop) and a scenario per attribute of planning/mods/openblocks.features.json. Done: the file exists and make contract-check passes for projector.

Size: ~60k tokens.
Covers: projector
Read first: spec projector (block), projector (tile entity)
Java: BlockProjector, TileEntityProjector
Files: planning/mods/openblocks.contract_b/projector.json

## Comments

### 2026-12-30T02:03:19Z · @test-smith

[test-smith] done: Writer B contract for the projector (9 scenarios) written from BlockProjector and TileEntityProjector, ContainerProjector and GuiProjector; check_b reports only the normal 'in the contract, not in the port' line plus one attribute with no scenario: the light value, which no step can read.
Files: planning/mods/openblocks.contract_b/projector.json
TESTS: 9 scenarios added for projector (levels 1, 1, 3, 3, 3, 3, 3, 3, 5). E2E: dry-run not run (brief says build nothing, run no e2e target). Java facts used: shape [0,0,0,16,8,16] (setBlockBounds 0,0,0 to 1,0.5,1); facing none (no rotation mode, no onBlockPlacedBy; rotation is a synced field, not the meta); faces north/south/east/west and the top/bottom default icon are vanilla stone_slab_side and stone_slab_top, so faces are minecraft:block/ names; gui 176 x 234, title empty string (super(..., "")), one slot at (79, 130), no gauges (the GUI draws the hologram and two rotate buttons, no bars); the rotate buttons are at (7,130) and (152,130), 13 x 13, so click centres (13,136) and (158,136). Items: empty map id openblocks:empty_map and height map openblocks:height_map, from the outline entries empty_map and height_map (the Java names them only by ItemEmptyMap and ItemHeightMap). The projector's rotation and mapId are synced fields saved through SyncedTileEntity's super call under their field names (the outline's projector_block_entity entry says so; the TileEntity's writeToNBT calls super, so the saved data should have them): the rotation scenarios read expect_data 'rotation'. NOT TESTABLE, named: (1) the light value 10 when active (the number is read by the game's lighting, no step reads a light level), so the level-3 attribute 'light 10 ...' has no scenario and check_b names it; the active-state half is tested by the active scenarios; (2) iron material, creative tab tabOpenBlocks, not opaque, not a cube and the render passes (no step reads a material, a tab, opacity or a render pass; contract-check's shape and faces cover the geometry and textures); (3) the stone slab texture pixels (contract-check's faces); (4) sounds and particles (none in the Java; the 'no sounds, no particles' part has no step); (5) hardness 1.0 and the stone step sound of the break scenario (the break uses a ctl setblock ... destroy, which drops the block's loot; the builder should confirm the mod's inventory drop is what that item entity is, since the drop in the Java is the OpenBlock rule and a player break is not a step); (6) redstone none is tested by one scenario only. Assumptions for the builder: (a) a ctl setblock with destroy triggers the OpenBlock inventory drop; (b) an insert of openblocks:empty_map into the projector's slot goes through onInventoryChanged, so the empty map is upgraded and the active bit set (the outline's upgradeToMap clause); (c) the rotate clicks land on the GUI's own buttons with size [176, 234]; the rotation data is read after close. The rotation scenarios cover the attribute 'right click opens the projector's screen ...' because no outline attribute names the rotate buttons; that is a reading choice, not a new attribute.

## Resolution

### 2026-12-30T02:03:19Z · @conductor

Writer B contract for the projector (9 scenarios) written from BlockProjector and TileEntityProjector, ContainerProjector and GuiProjector; check_b reports only the normal 'in the contract, not in the

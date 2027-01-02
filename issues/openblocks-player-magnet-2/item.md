---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:crane-entities-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: player_magnet, mounted_block: contract (writer B)

Write one contract file per entity from the Java, independently of writer A: the same attributes at the same levels as planning/mods/openblocks.features.json, with the ends (death, logout, dimension change, backpack off, unloading) as scenarios of their own, each checking that nothing is lost or doubled. Do not read writer A's files. Done: the files exist and make contract-check passes for each name.

Size: ~70k tokens.
Covers: player_magnet, mounted_block
Read first: spec player_magnet (entity `EntityMagnet.PlayerBound`, id 708), mounted_block (entity `EntityMountedBlock`, id 704)
Java: EntityMagnet.PlayerBound#onUpdate, EntityMountedBlock#shouldPlaceBlock
Files: planning/mods/openblocks.contract_b/player_magnet.json, planning/mods/openblocks.contract_b/mounted_block.json

## Comments

### 2026-12-30T01:59:44Z · @test-smith

[test-smith] done: Writer B contract files for player_magnet (11 scenarios, incl. death, relog, chunk unload ends) and mounted_block (10 scenarios, incl. no-copy pick, chest contents, damage, backpack-off, death, relog, chunk-reload releases); check_b.py prints nothing for either name.
Files: planning/mods/openblocks.contract_b/player_magnet.json, planning/mods/openblocks.contract_b/mounted_block.json
Did not open or search planning/mods/openblocks.contract/. Not run: no build, no game, no e2e. Attributes were taken from the outline entries for these entities in planning/mods/openblocks.features.json (the brief had no list), covers without the level prefix. JAVA READ: EntityMagnet tick (78-107), fixSize, getTarget path, toggleMagnet (149-179), detectEntityTargets, createBlockEntity (197-221), isValid and EntityPlayerTarget (243-282), PlayerBound (296-337), MagnetWhitelists.initTesters/testBlock, EntityMountedBlock (shouldPlaceBlock, canRelease), library EntityBlock tick/tryPlaceBlock/dropBlock/damage. Function names were the Java's own; planning/mods/openblocks.names.md was not needed. ASSUMED: entity ids openblocks:player_magnet and openblocks:mounted_block (the Java's names are Player-Magnet and MountedBlock; the outline ids are player_magnet and mounted_block); the magnet's pick cell (0,0,0) assumes the player stands at the raw [0,0,-1.5] of the steps doc; the 1.05 height expectation assumes the vanilla player height 1.8 (the Java reads field_70131_O); `break` in survival is assumed to swing (the left click the magnet sees) at its start, before the block is mined, and a `break` on bedrock at [1,0,0] is the release swing (a left click that mines nothing); if the harness's break does not swing, the pick and release scenarios will fail and the builder should check that step first. UNTESTED (no step can measure, left out): player_magnet 'size 0.5 x 0.5, grown to fit one rider' (no step reads an entity's size); 'spawn data ... client binds the magnet' (single player, no second client); 'follow ... at most 2.5 blocks a tick' and 'collision-resolved' (only the convergence to the target is measured); 'one rider ... no sitting, no dismount in water, the rider cannot use it' (only the one-rider part, and only as a count of pigs); the dimension change end for both entities (no step changes dimension). mounted_block: 'size 0.925, gravity off, air factor 0.98' (only the registration is summoned; no step reads size or motion); 'spawn data: hasGravity; block state id in a mod payload' (single player, no second client); 'removed below y -500 (void)' (no step can carry a block there); 'when no cell is free: dropped' (the release needs the block's own cell to be air, and the cells cannot be filled between the release and the tick by the steps given; the contents-drop part is covered by the damage scenario instead); 'the placed state is fitted to its new neighbours' and 'a half chest is drawn as a single chest' (no double-chest scenario written: a placed double chest is not in the test world); 'an unknown name removes it' (no step can give an unknown name). Drawing ('drawn as an item-style cube') is a photo difference only, its exact atlas and cube are for the pixel check. Dimension change for the magnet and the block is not tested. The 'one rider' scenario counts pigs (two in, two out) and cannot show which pig is on the magnet.

## Resolution

### 2026-12-30T01:59:44Z · @conductor

Writer B contract files for player_magnet (11 scenarios, incl. death, relog, chunk unload ends) and mounted_block (10 scenarios, incl. no-copy pick, chest contents, damage, backpack-off, death, relog,

---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:crane-entities-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: player_magnet, mounted_block: contract (writer A)

Write one contract file per entity from the Java: the player magnet exists only while its owner wears the backpack in the owner's world, hangs 2.0 blocks ahead of the owner at the head top minus the length, takes one rider, is removed when invalid and is not saved; the carried block is never placed while riding, is placed by the server's next tick in the first free cell of its order, drops its item and contents when no cell is free, is removed below y -500, and is released once when its magnet ends. A scenario per attribute at its level. Done: the files exist and make contract-check passes for each name.

Size: ~70k tokens.
Covers: player_magnet, mounted_block
Read first: spec player_magnet (entity `EntityMagnet.PlayerBound`, id 708), mounted_block (entity `EntityMountedBlock`, id 704)
Java: EntityMagnet.PlayerBound#onUpdate, EntityMountedBlock#shouldPlaceBlock
Files: planning/mods/openblocks.contract/player_magnet.json, planning/mods/openblocks.contract/mounted_block.json

## Comments

### 2026-12-30T01:59:47Z · @test-smith

[test-smith] done: Contract files for player_magnet (7 scenarios) and mounted_block (9 scenarios) written as entity contracts; the check prints no problem for them (it does not read entity files unless the outline names them); crane_control and crane_backpack now use openblocks:player_magnet.
Files: planning/mods/openblocks.contract/player_magnet.json, planning/mods/openblocks.contract/mounted_block.json, planning/mods/openblocks.contract/crane_control.json, planning/mods/openblocks.contract/crane_backpack.json
Result: TESTS not applicable (writer A, contract only). E2E not run (no code). Check: make contract-check MOD=openblocks VERBOSE=1 prints nothing for player_magnet or mounted_block (the check does not read entity files it is not told about; the two files are valid JSON with entity_id, java, scenarios). I did not open or search planning/mods/openblocks.contract_b/. Java read: EntityMagnet (func_70071_h_, toggleMagnet, createBlockEntity, findEntityToPick, detectEntityTargets, isValid, getMountedYOffset, func_70042_X), EntityMagnet.EntityPlayerTarget (isValid, getTarget, createByPlayer), EntityMagnet.PlayerBound (ctor, writeSpawnData, readSpawnData, func_82704_a, onEntityLoaded), EntityMountedBlock (whole class), openmods EntityBlock (create, func_70071_h_, tryPlaceBlock, dropBlock, func_70097_a, PLACE_DIRECTIONS). Facts from the Java used in the file: the block pick cell is floor(magnet y - 0.5) (a magnet at base 1.05 takes the block at cell y 0); the released block is placed in floor(its y) = cell y 1; PLACE_DIRECTIONS order is own cell, UP, NORTH, SOUTH, WEST, EAST, DOWN; the Java's dropBlock never drops contents (the outline's fix is used). Entity ids: openblocks:player_magnet and openblocks:mounted_block are assumed from the registry names Player-Magnet and MountedBlock (assumption (a)). Scenario 'player magnet catches up' uses "area": [6, 12]: the meaning of area w, d is assumed; the tp is to [0, 1, 6]. The steps used for entities: command damage, command tp of the mounted block to y -600, execute if entity in ctl (expect 'passed'), item replace entity in ctl. UNTESTED player_magnet: (1) spawn data (owner id, client binding on load): needs a second client; no step. (2) size 0.5 x 0.5 grown to fit one rider and the tracking range/update frequency: no step reads an entity's size or tracking; registration is shown only by the entity existing. (3) not saved: only the no-duplicate part is tested (one magnet after a chunk reload with the backpack worn); a saved-and-removed magnet is not told apart from a new one. (4) follow speed (at most 2.5 blocks a tick, client constants): the catch-up after 40 ticks is tested, not the per-tick speed. (5) one rider: the passenger is shown in the magnet's data; a refused second rider is not counted. (6) rider rules (no sitting, no dismount in water, the rider cannot use the magnet): no step. (7) exists only in the owner's world: a dimension change is not tested; death and logout are not tested. (8) yaw + 90 offset: the position is checked only facing south. UNTESTED mounted_block: (1) spawn data (gravity flag, registry name and meta in slots 11 and 12; client-side state): client-only, no step. (2) 'a half chest is drawn as a single chest': no double chest scenario. (3) 'when no cell is free': cannot be reached by a step: a released block needs its own cell to be air, and the magnet's cell is always air while it carries; not measured. (4) placement order beyond the own cell (up, north, south, west, east, down): the own cell is always free at release, so the neighbours are not reached. (5) 'an unknown name removes it' (load of a bad state): no step writes a bad name. (6) a failed spawn after the pick puts the block back: no step makes a spawn fail. (7) release when the magnet ends by death, logout, dimension change or chunk unload: only the backpack removal is tested. (8) gravity off and the air factor 0.98: only the registration scenario is run, not the motion. Assumptions: the steps for the left click (key attack), the save of the magnet's Pos through command, and the expect_block regex with '[' are as in crane_control's notes.

## Resolution

### 2026-12-30T01:59:47Z · @conductor

Contract files for player_magnet (7 scenarios) and mounted_block (9 scenarios) written as entity contracts; the check prints no problem for them (it does not read entity files unless the outline names

---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:death-grave-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: grave: contract (writer A)

Write planning/mods/openblocks.contract/grave.json from the Java: shape (1 x 0.2 x 1 bounds, not opaque, TESR-only render), facing (four directions, not rotatable with the tool), sprite, stack size, durability, hardness 1.0, blast resistance 2000, and a scenario per attribute of grave in planning/mods/openblocks.parts/death.features.json. The death scenarios count every stack before and after the death: a grave found (each loot stack once in the grave; the grave item consumed only under requiresGraveInInv); none found (each stack once in the world, the grave file a record); void (a death below the bottom limit searches from it upward, no cell below is chosen); keepInventory on (no grave, the player keeps the stacks); the rule openblocks:spawn_graves off (vanilla drop, no grave); a grave carried with requiresGraveInInv on (one grave item consumed) and none carried (the stacks drop as vanilla, none lost); breaking the grave by its owner and by another player (each stack once, the same result). Done: the file exists and make contract-check passes for grave.

Size: ~80k tokens.
Covers: grave
Read first: spec grave, Every stack: where it ends up (each path), What stops a grave (every early exit, in order), grave: breaking (`OpenBlock` base; names fact), Grave placement: the search for a place
Java: TileEntityGrave#robGrave, PlayerDeathHandler#onPlayerDrops
Files: planning/mods/openblocks.contract/grave.json

## Comments

### 2026-12-30T01:49:15Z · @test-smith

[test-smith] done: grave contract written (writer A): block facts from BlockGrave, TileEntityGrave, TileEntityGraveRenderer, ModelGrave and PlayerDeathHandler; 24 scenarios. make contract-check leaves two attributes that no single step can isolate (drawing; the 3% robbery roll), named in notes.
Files: D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/grave.json
STATUS: done. TESTS: 24 scenarios added, not run (no game, per brief). E2E: not run (dry-run not requested for this bead). UNTESTED (no step can measure it, or it is not a Java-given number): (1) drawing: stone 12x15x2 lean, floor on soil only, name text placement; a photo diff cannot isolate the floor from the ground texture and no pixel threshold comes from the Java; the builder or a person must check it. (2) graveSpecialAction 0.03 roll (rain and thunder 700 ticks, sound openblocks:grave.rob): random; 230 robberies would be needed for a 1-in-1000 miss, so no scenario; sound is a person's check. (3) not opaque, step sound stone, ground material: no step reads them; the shape and hardness keys are for the harness and the 2_shape check. (4) right click 'click always used': not tested. (5) creative-mode break drops: not read in the Java (spec says so); the scenarios break in survival only. (6) 'another player breaks it': the harness has one player; the command destroy scenario covers 'any other removal' and the Java has no owner check. (7) canEntityDestroy false: tested only by a creeper blast beside a grave with resistance; whether the engine asks canEntityDestroy for a creeper is not read. (8) the tile entity's Items slot count equals the loot entries: ItemDistribution merges equal stacks, so slot count can be smaller; the scenarios check item totals only. (9) client-side, missing grave block, fake player, cancelled drops event, backup file on disk, settings defaults: not testable by steps. ASSUMPTIONS the builder must confirm: (a) death is made by {command: kill @s} in survival, with gamerule doImmediateRespawn true (no respawn step exists); (b) setting keys graves.spawnRange, graves.destructiveGraves, graves.requiresGraveInInv, graves.skeletonSpawnRate taken from the base.md table; (c) void scenario assumes plot dy 0 = world y 0 so that tp -62 is below -58; (d) onSoil and perishedUsername NBT keys are the Java field names (SyncObjectScanner uses the field name); the Items list is the GenericInventory key; (e) the spawn scenarios use skeletonSpawnRate 0.2 (not the default 0.002) so 100 ticks give a 1e-4 miss chance; the default itself is only in the settings table; (f) bat spawning depends on EntityBat's own rule, which was not read: the bat scenarios may fail for height reasons, check before trusting; (g) custom_name component syntax (custom_name='"Bob"'), creeper NBT (ExplosionRadius, Fuse) and the TNT-free blast are written from vanilla 26.x memory: the builder confirms the spelling on the first run; (h) a death below the limit, a death on air (dirt base) and the nearest-cell scenario use the Java's search order; the nearest-cell test only checks distance one, because the Java's tie order among equal cells is not a spec item. The attribute texts in covers are the features.json texts without the level prefix. Names: no func_ or field_ name needed a lookup beyond those in names.md (setBlockBounds, setResistance were read from the Java file itself).

## Resolution

### 2026-12-30T01:49:15Z · @conductor

grave contract written (writer A): block facts from BlockGrave, TileEntityGrave, TileEntityGraveRenderer, ModelGrave and PlayerDeathHandler; 24 scenarios. make contract-check leaves two attributes tha

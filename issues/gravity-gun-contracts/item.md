---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:entities-tests-a
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contracts (A): block in flight, targeting, pick up, launch, fuel

Write planning/mods/gravrust_gun.contract/<name>.json for the five, with a scenario at its level for every attribute the outline gives them, expectations from the Java. The gun is gravrust_gun:gravrust_gun or gravrust_gun:supercharged_gravity_gun, held; the use key picks up and lets go, the attack key launches (steps `key` and `look`, planning/harness.md, Scenario steps). block: count the block in the world and gravrust_gun:block entities before, while held and after letting go; the chest and spawner by expect_container and expect_data after landing; for the drop, let it come down into a cell that holds a torch or a bottom slab; /kill and /tp do nothing to this entity, so wait for it to land. targeting and pick_up: compare a target in reach with the same one behind a wall or 6 blocks away; keep mobs in place with slowness or walls. launch: compare how far the same thing flies with each gun, measured with `data`, at tick rate 20. For the unrolled chest, set one with a LootTable in its data and let it come down in the same way. fuel: the default fuel is minecraft:glowstone_dust (redstone only with customFuel 1); the fuel-on cases need graviGunFuel 1 in the mod's settings; if the harness cannot set it, write the scenarios and report that as a follow_up. Done: every attribute of the five is in some scenario's covers.

Size: ~150k tokens.
Covers: block, targeting, pick_up, launch, fuel
Read first: spec Block in flight entity, Targeting, Which blocks the gun takes, Picking up, Launching, Fuel counting
Java: EntityHelper#tryThrow, EntityBlock#j_
Files: planning/mods/gravrust_gun.contract/block.json, planning/mods/gravrust_gun.contract/targeting.json, planning/mods/gravrust_gun.contract/pick_up.json, planning/mods/gravrust_gun.contract/launch.json, planning/mods/gravrust_gun.contract/fuel.json

## Comments

### 2026-12-28T16:14:47Z · @test-smith

[test-smith] done: Contracts A written: 30 scenarios for block, targeting, pick_up, launch and fuel; every outlined attribute is covered at its level. None has been played in a game. The e2e dry run fails before reaching them, on the creative tab naming items not built yet; 3 fuel scenarios need a harness setting that no documented step provides.
Files: planning/mods/gravrust_gun.contract/block.json, planning/mods/gravrust_gun.contract/targeting.json, planning/mods/gravrust_gun.contract/pick_up.json, planning/mods/gravrust_gun.contract/launch.json, planning/mods/gravrust_gun.contract/fuel.json
STATUS: done. TESTS: 30 scenarios added (block 8, targeting 4, pick_up 8, launch 6, fuel 4), none played live. CHECKS: cargo test passes (1 test, none added). e2e-gen: nothing new. contract-check OWNER=test-smith passes; without OWNER it reports the two guns missing from the port (content-author). test-gaps exits 2 with 'no contract to read'. A throwaway script confirmed that every attribute is covered at its level, scenario names are unique, fixed positions lie inside the patch and command templates format. E2E: dry run FAILS: data/gravrust_gun/horizon/creative_tab/gravrust_gun.json: gravrust_gun:gravrust_gun is not one of this mod's items or block items. So the harness has not validated these files. UNTESTED: nothing without a scenario; fuel-on cannot be played until the harness can set graviGunFuel. I did not see contract_b. HOW THEY PLAY: clicks are ctl 'mouse right click' and 'mouse left click' (from horizon-ctl's command list in the main checkout; horizon/ is empty in this worktree), because the ticket's `key` step is documented for keyboard keys. Whether these clicks reach key_mapping_pre, which the port's keys use, is not verified. ASSUMPTIONS to check on the first live run: /tp and execute positioned with whole numbers centre on the cell; players still move under tick freeze (standing on the block); the dragon with DragonPhase 10 keeps its body about 3 blocks ahead for a few ticks; the experience orb is still on the ray when the click comes (if not, that part proves less but does not fail); reload_chunk works while a block is held. The item frame scenario tests that it is held (the next press only lets go), not that it moves.

## Resolution

### 2026-12-28T16:14:48Z · @conductor

Contracts A written: 30 scenarios for block, targeting, pick_up, launch and fuel; every outlined attribute is covered at its level. None has been played in a game. The e2e dry run fails before reachin

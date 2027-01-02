---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:entities-tests-b
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contracts (B): block in flight, targeting, pick up, launch, fuel

Write planning/mods/gravrust_gun.contract_b/<name>.json for the five, with a scenario at its level for every attribute the outline gives them, expectations from the Java. The gun is gravrust_gun:gravrust_gun or gravrust_gun:supercharged_gravity_gun, held; the use key picks up and lets go, the attack key launches (steps `key` and `look`, planning/harness.md, Scenario steps). block: count the block in the world and gravrust_gun:block entities before, while held and after letting go; the chest and spawner by expect_container and expect_data after landing; for the drop, let it come down into a cell that holds a torch or a bottom slab; /kill and /tp do nothing to this entity, so wait for it to land. targeting and pick_up: compare a target in reach with the same one behind a wall or 6 blocks away; keep mobs in place with slowness or walls. launch: compare how far the same thing flies with each gun, measured with `data`, at tick rate 20. For the unrolled chest, set one with a LootTable in its data and let it come down in the same way. fuel: the default fuel is minecraft:glowstone_dust (redstone only with customFuel 1); the fuel-on cases need graviGunFuel 1 in the mod's settings; if the harness cannot set it, write the scenarios and report that as a follow_up. Done: every attribute of the five is in some scenario's covers.

Size: ~150k tokens.
Covers: block, targeting, pick_up, launch, fuel
Read first: spec Block in flight entity, Targeting, Which blocks the gun takes, Picking up, Launching, Fuel counting
Java: EntityHelper#tryThrow, EntityBlock#j_
Files: planning/mods/gravrust_gun.contract_b/block.json, planning/mods/gravrust_gun.contract_b/targeting.json, planning/mods/gravrust_gun.contract_b/pick_up.json, planning/mods/gravrust_gun.contract_b/launch.json, planning/mods/gravrust_gun.contract_b/fuel.json

## Comments

### 2026-12-28T16:22:30Z · @test-smith

[test-smith] done: Contracts (B) for block, targeting, pick_up, launch and fuel written: 37 scenarios, every outlined attribute covered at its level. None has been played: the mod has no items yet.
Files: planning/mods/gravrust_gun.contract_b/block.json, planning/mods/gravrust_gun.contract_b/targeting.json, planning/mods/gravrust_gun.contract_b/pick_up.json, planning/mods/gravrust_gun.contract_b/launch.json, planning/mods/gravrust_gun.contract_b/fuel.json
STATUS: done. TESTS: 37 scenarios added (block 9, targeting 6, pick_up 11, launch 6, fuel 5); cargo test passes (1 test, not mine); e2e-gen: nothing new. E2E: dry-run FAIL, before it reaches any scenario: 'creative_tab/gravrust_gun.json: gravrust_gun:gravrust_gun is not one of this mod's items or block items' (the items are not built yet). Instead every step was expanded with the harness's own scenario_steps without an error. UNTESTED: no attribute lacks a scenario, but no scenario has been run or seen to fail. INDEPENDENCE: I did not open the other contract folder, but the brief itself listed the names of the scenarios 'already in the contract' for these five, so I saw those names (not their steps or numbers). LIKELY TO NEED A LOOK when first played: (1) the solid and reload scenarios of block click, then 'tick freeze', and rely on the block still being in the air; they check that. (2) The experience orb scenario passes if the click misses the orb, which is moving. (3) The dragon scenario relies on DragonPhase 10 keeping it in place. (4) The fireball scenario proves it reaches a wall 24 blocks away, not that its own acceleration became velocity / 8: plain drag alone would also take it there. (5) An item frame does not follow the player, so holding it is shown by what the next click does. The four fuel-on scenarios set gravigun.graviGunFuel with the 'config' step and are marked with harness_config_step, as settings.json does.

## Resolution

### 2026-12-28T16:22:31Z · @conductor

Contracts (B) for block, targeting, pick_up, launch and fuel written: 37 scenarios, every outlined attribute covered at its level. None has been played: the mod has no items yet.

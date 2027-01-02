---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- step:2
- mod:gravrust_gun
- role:test-smith
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Settle the contract differences

Settle the 20 differences make contract-compare MOD=gravrust_gun reports between gravrust_gun.contract and gravrust_gun.contract_b, from the Java, correcting both files.

## Comments

### 2026-12-28T16:48:01Z · @test-smith

[test-smith] done: Settled all 20 contract differences: contract-compare lists 0.
Files: planning/mods/gravrust_gun.contract/block.json, planning/mods/gravrust_gun.contract/block_look.json, planning/mods/gravrust_gun.contract/fuel.json, planning/mods/gravrust_gun.contract/gun_model_fancy.json, planning/mods/gravrust_gun.contract/gun_model_simple.json, planning/mods/gravrust_gun.contract/held_gun.json, planning/mods/gravrust_gun.contract/hold_and_drop.json, planning/mods/gravrust_gun.contract/keys_and_packets.json, planning/mods/gravrust_gun.contract/launch.json, planning/mods/gravrust_gun.contract/launch_kick.json, planning/mods/gravrust_gun.contract/lightning_supercharge.json, planning/mods/gravrust_gun.contract/pick_up.json, planning/mods/gravrust_gun.contract/pull.json, planning/mods/gravrust_gun.contract/recipes.json, planning/mods/gravrust_gun.contract/sounds.json, planning/mods/gravrust_gun.contract/targeting.json, planning/mods/gravrust_gun.contract/thrown_creepers.json, planning/mods/gravrust_gun.contract/thrown_damage.json, planning/mods/gravrust_gun.contract/zombie_gun.json, planning/mods/gravrust_gun.contract/supercharged_gravity_gun.json, planning/mods/gravrust_gun.contract_b/supercharged_gravity_gun.json
STATUS: done. TESTS: 0 added; cargo test passes (12). E2E: see handback for the dry run. 19 ids added to A (the schema gives each feature an id). supercharged use rewritten in A and B from EntityHelper#tryGrab line 198 (grab reach 4), 201-203 (pull starts only on a miss), TickHandlerServer#playerTick 224 and 275-328 (pull 15, full blocks), EntityHelper#tryThrow 329-333 (launches what is held or an entity aimed at within 15). No scenario changed. NOT RUN: make e2e-gen, because it writes mods/gravrust_gun/tests/, outside the paths given for this ticket. contract-check still reports the two gun items missing from the port (content-author; not built yet). Both contract folders were opened, as this ticket requires.

### 2026-12-28T16:49:02Z · @test-smith

[test-smith] done: Settled all 20 contract differences: contract-compare lists 0.
Files: planning/mods/gravrust_gun.contract/block.json, planning/mods/gravrust_gun.contract/block_look.json, planning/mods/gravrust_gun.contract/fuel.json, planning/mods/gravrust_gun.contract/gun_model_fancy.json, planning/mods/gravrust_gun.contract/gun_model_simple.json, planning/mods/gravrust_gun.contract/held_gun.json, planning/mods/gravrust_gun.contract/hold_and_drop.json, planning/mods/gravrust_gun.contract/keys_and_packets.json, planning/mods/gravrust_gun.contract/launch.json, planning/mods/gravrust_gun.contract/launch_kick.json, planning/mods/gravrust_gun.contract/lightning_supercharge.json, planning/mods/gravrust_gun.contract/pick_up.json, planning/mods/gravrust_gun.contract/pull.json, planning/mods/gravrust_gun.contract/recipes.json, planning/mods/gravrust_gun.contract/sounds.json, planning/mods/gravrust_gun.contract/targeting.json, planning/mods/gravrust_gun.contract/thrown_creepers.json, planning/mods/gravrust_gun.contract/thrown_damage.json, planning/mods/gravrust_gun.contract/zombie_gun.json, planning/mods/gravrust_gun.contract/supercharged_gravity_gun.json, planning/mods/gravrust_gun.contract_b/supercharged_gravity_gun.json
STATUS: done. TESTS: 0 added; cargo test passes (12). E2E: dry run FAILS: creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, which is not an item of the mod yet (gun items not built; not caused by this ticket). 19 ids added to A (the schema gives each feature an id). supercharged use rewritten in A and B from EntityHelper#tryGrab line 198 (grab reach 4), 201-203 (pull starts only on a miss), TickHandlerServer#playerTick 224 and 275-328 (pull 15, full blocks), EntityHelper#tryThrow 329-333 (launches what is held or an entity aimed at within 15). No scenario changed. NOT RUN: make e2e-gen, because it writes mods/gravrust_gun/tests/, outside the paths given for this ticket. contract-check still reports the two gun items missing from the port (content-author; not built yet). Both contract folders were opened, as this ticket requires.

### 2026-12-28T16:49:02Z · @conductor

Report filed, status not changed to done: issuectl close gravity-gun-settle: Error: validation: issue gravity-gun-settle already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

### 2026-12-28T16:49:44Z · @test-smith

[test-smith] done: Settled all 20 contract differences: contract-compare lists 0.
Files: planning/mods/gravrust_gun.contract/block.json, planning/mods/gravrust_gun.contract/block_look.json, planning/mods/gravrust_gun.contract/fuel.json, planning/mods/gravrust_gun.contract/gun_model_fancy.json, planning/mods/gravrust_gun.contract/gun_model_simple.json, planning/mods/gravrust_gun.contract/held_gun.json, planning/mods/gravrust_gun.contract/hold_and_drop.json, planning/mods/gravrust_gun.contract/keys_and_packets.json, planning/mods/gravrust_gun.contract/launch.json, planning/mods/gravrust_gun.contract/launch_kick.json, planning/mods/gravrust_gun.contract/lightning_supercharge.json, planning/mods/gravrust_gun.contract/pick_up.json, planning/mods/gravrust_gun.contract/pull.json, planning/mods/gravrust_gun.contract/recipes.json, planning/mods/gravrust_gun.contract/sounds.json, planning/mods/gravrust_gun.contract/targeting.json, planning/mods/gravrust_gun.contract/thrown_creepers.json, planning/mods/gravrust_gun.contract/thrown_damage.json, planning/mods/gravrust_gun.contract/zombie_gun.json, planning/mods/gravrust_gun.contract/supercharged_gravity_gun.json, planning/mods/gravrust_gun.contract_b/supercharged_gravity_gun.json
STATUS: done. TESTS: 0 added; cargo test passes (12). E2E: dry run FAILS: creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, which is not an item of the mod yet (gun items not built; not caused by this ticket). 19 ids added to A (the schema gives each feature an id). supercharged use rewritten in A and B from EntityHelper#tryGrab line 198 (grab reach 4), 201-203 (pull starts only on a miss), TickHandlerServer#playerTick 224 and 275-328 (pull 15, full blocks), EntityHelper#tryThrow 329-333 (launches what is held or an entity aimed at within 15). No scenario changed. NOT RUN: make e2e-gen, because it writes mods/gravrust_gun/tests/, outside the paths given for this ticket. contract-check still reports the two gun items missing from the port (content-author; not built yet). Both contract folders were opened, as this ticket requires.

### 2026-12-28T16:49:44Z · @conductor

Report filed, status not changed to done: issuectl close gravity-gun-settle: Error: validation: issue gravity-gun-settle already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T16:48:01Z · @conductor

Settled all 20 contract differences: contract-compare lists 0.

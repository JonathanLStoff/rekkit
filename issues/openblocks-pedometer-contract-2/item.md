---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-pedometer-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: pedometer: contract (writer B)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section pedometer. Done: the file exists and make contract-check passes for pedometer.

Size: ~40k tokens.
Covers: pedometer
Read first: spec pedometer
Files: planning/mods/openblocks.contract_b/pedometer.json

## Comments

### 2026-12-30T00:38:30Z · @test-smith

[test-smith] partial: pedometer contract written from ItemPedometer, PedometerHandler and the en_US lang strings; sound, client-only chat and the moving icon are untested (no harness step).
Files: planning/mods/openblocks.contract_b/pedometer.json
TESTS: 5 scenarios (registration, recipe www/rcr/www with planks, redstone, clock; start on right click; sneak reset; walking 20 blocks then data lines: total distance 19-21 m, speed in m/tick, total time in ticks). Chat strings taken from en_US.lang keys. UNTESTED: 'L3: icon is moving when velocity squared is above 0.01' (rendered icon not readable by a step); 'L3: ... plays openblocks:pedometer.use ... chat on the client only' (sound step missing; client-only chat not checkable by expect_message alone). One contract-check run reported a placeholder scenario 'pedometer right-click in the air does nothing visible...' that is not in my file; it was gone on re-run, and I did not open the other contract folder. Recipe uses minecraft:oak_planks for the planks tag and minecraft:clock. Sneak key step names ('sneak', 'release_sneak') follow no confirmed harness step list: check against planning/harness.md when the harness is built. No E2E run (no code yet; contract-check passes).

## Resolution

### 2026-12-30T00:42:59Z · @conductor

The contract file is written and read by the conductor or the check. What it leaves open (attributes without a scenario, step spelling) is settled with the other writer's file in this step's settle ticket.

---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:block_entities-tests-crystal-a
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (A): soul crystal

Write planning/mods/oxidized_shards.contract/soul_crystal.json: shape (the box of setBlockBounds, 0.2 to 0.8 wide and 0.2 to 2 high), facing none, faces (crystal.png, drawn by code), gui null, energy null, and a scenario for every attribute of soul_crystal in the outline, those of the blocks part too. Done: the file is valid, each outlined attribute covered.

Size: ~60k tokens.
Covers: soul_crystal
Read first: spec 3.3 Soul crystal, Soul crystal block entity, Soul crystal look, Block properties
Java: BlockSoulTower:4-32, ModelSoulTower:6-25
Files: planning/mods/oxidized_shards.contract/soul_crystal.json

## Comments

### 2026-12-28T16:01:12Z · @test-smith

[test-smith] done: soul_crystal contract written: shape, facing, faces, gui, energy, light, and 4 scenarios covering all 3 outlined attributes. Not played live: the mod does not exist yet.
Files: planning/mods/oxidized_shards.contract/soul_crystal.json, mods/oxidized_shards/tests/e2e_actions.json
STATUS: done. TESTS: 4 scenarios added, none played (no port). E2E: dry-run could not run ('no mod oxidized_shards under mods/'); cargo test could not run (no mods/oxidized_shards/Cargo.toml). contract-check reports only 'in the contract, not in the port' for soul_crystal. Scenarios: opens nothing (a chest is opened first as a control); drops itself to a wooden pickaxe, nothing by hand; light 0 before, 15/14/13 at 0/1/2 blocks, 0 after removal; and an extra one with no outlined attribute, standing on the collision box 2 blocks up. make e2e-gen added one draft entry (minecraft:stick on minecraft:chest and oxidized_shards:soul_crystal) to mods/oxidized_shards/tests/e2e_actions.json, a file already there from an earlier run; I left it marked draft. UNTESTED: the light checks use an inline 'execute if predicate {condition:location_check, light}' whose syntax no other contract I found uses, so it is unconfirmed on this game version; the rendered look (three pulsing layers, bob, spin) and pistons not moving it have no scenario, neither being an outlined attribute. I did not see contract_b.

## Resolution

### 2026-12-28T16:01:12Z · @conductor

soul_crystal contract written: shape, facing, faces, gui, energy, light, and 4 scenarios covering all 3 outlined attributes. Not played live: the mod does not exist yet.

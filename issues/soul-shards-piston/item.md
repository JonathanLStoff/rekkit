---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- step:3
- mod:oxidized_shards
- role:test-smith
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: A piston scenario of the soul crystal that proves something

In planning/mods/oxidized_shards.contract/soul_crystal.json the scenario "piston does not move the soul crystal [b]" is a placeholder: nothing it reads can change when the block works (`make contract-check MOD=oxidized_shards` says so). Make it prove what its name says, from BlockSoulTower and vanilla 1.4.7's rule for blocks with a tile entity: after the piston has fired, the crystal is still at its place, the piston has not extended, and nothing is where the crystal would have been pushed to. If the scenario of the same name without [b] already proves all of this, delete the [b] one instead and say so.

Covers: soul_crystal
Files: planning/mods/oxidized_shards.contract/soul_crystal.json
Done when: `make contract-check MOD=oxidized_shards` has no line about soul_crystal's scenarios. The scenarios are played in step 8, that does not make this ticket partial.

## Comments

### 2026-12-28T17:51:44Z · @test-smith

[test-smith] done: The soul crystal's [b] piston scenario now proves the crystal blocks a powered piston; contract-check is clean. Not played yet (step 8).
Files: planning/mods/oxidized_shards.contract/soul_crystal.json
STATUS: done
TESTS: 0 added, 1 scenario strengthened with 2 checks. cargo test exits clean but the output I saw (last 25 lines) shows only targets with 0 tests.
E2E: dry-run pass (setup only, nothing played)
UNTESTED: the scenario has not been played in the game; that is step 8.

Kept, not deleted: soul_crystal.json has no scenario of the same name without [b]. After both pistons are powered it now checks: the control piston (1,0,3) is extended=true and its cobblestone moved to (-1,0,3); the crystal's piston (1,0,0) is extended=false; the crystal is still at (0,0,0); (-1,0,0) is air.
Basis: BlockSoulTower extends akb and creates TESoulTower (BlockSoulTower.java:3,15-17), and the spec says pistons do not move these blocks (block entities). Vanilla's own piston code was not looked up: the rule that 1.4.7 pistons refuse tile-entity blocks is from the ticket, the spec and my own knowledge.

make e2e-gen was run as the brief asks. It added 46 draft interactions and 1 custom_recipe_types entry to mods/oxidized_shards/tests/e2e_actions.json. Nearly all come from other contracts, none from this change, so I restored the file to HEAD after checking that the diff was exactly those additions. contract-check and the dry run were run again after that.

## Resolution

### 2026-12-28T17:51:44Z · @conductor

The soul crystal's [b] piston scenario now proves the crystal blocks a powered piston; contract-check is clean. Not played yet (step 8).

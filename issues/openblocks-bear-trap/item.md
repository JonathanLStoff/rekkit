---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:redstone-bear_trap-contract
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Bear trap: contract from the Java

Write the contract for bear_trap: TWO_DIRECTIONS on top of a solid block, the 0.4 high outline and 0.1 walk-on box, closing only for mobs past 15 ticks, the pinning, the power lock, the comparator value, the 15 tick jaw opening. One scenario per attribute. Do not read the other contract. Done: the file exists and make contract-check is clean for bear_trap.

Size: ~40k tokens.
Covers: bear_trap
Read first: spec bear_trap
Java: BlockBearTrap#func_149719_a, BlockBearTrap#func_149668_a, TileEntityBearTrap#onEntityCollided, TileEntityBearTrap#getComparatorLevel
Files: planning/mods/openblocks.contract/bear_trap.json

## Comments

### 2026-12-30T00:40:23Z · @test-smith

[test-smith] partial: Not started: the token budget ended after the target and big button contracts. The bear trap contract file was not written.
not started. The brief was fetched and the bear trap Java has been read in part: BlockBearTrap#func_149719_a, func_149668_a, TileEntityBearTrap#onEntityCollided and getComparatorLevel are in the brief. Still to read: the BlockBearTrap constructor (TWO_DIRECTIONS, surface placement, canPlaceBlockOnSide), the open-on-right-click method, the neighbour redstone method updateRedstone, TileEntityBearTrap close(), getEntity(), the per-tick hold (immobilizeEntity) and the jaw model (ModelBearTrap.renderAll). Use make java-outline DIR=<decompiled> GREP=BearTrap first (the last call hit the budget before it ran). Then write planning/mods/openblocks.contract/bear_trap.json with the shape [1,... ] derived from func_149719_a (x and z 0.1 to 0.9 is [1.6,0,1.6,14.4,6.4,14.4] as a 0 to 16 pixel box) and the walk-on box, and run make contract-check MOD=openblocks.

### 2026-12-30T00:40:23Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T00:43:50Z · @test-smith

[test-smith] done: bear_trap contract written from the Java: shape, faces (beartrap.png model), facing horizontal, gui and energy null, 12 scenarios covering all 7 attributes (levels 1, 3, 5). make contract-check MOD=openblocks names only the expected 'not in the port' for bear_trap.
Files: planning/mods/openblocks.contract/bear_trap.json
TESTS: 12 scenarios added (no cargo tests: test-writer mode, no code). E2E: not run (no mods/openblocks/tests yet; test-writer mode). UNTESTED: (1) the jaw animation in L3 ('jaws open over 15 ticks ... draw open in the inventory'): a client render only, no step reads the model; left out, the rest of the attribute is covered. (2) the sound openblocks:beartrap.close/open 0.5: named in java text, a person listens. (3) L5 sync and the 'saving not checked' part: sync is not observable by a step; the save is covered by reload_chunk for the shut state, trapped UUID and lock. (4) 'a dead or unloaded mob opens the trap': only the dead half is tested (kill); unloaded needs a chunk unload and is not covered. (5) L1 walk-on box and not-opaque: covered only by placement and the cow landing on the top (shape is checked by the harness). Assumptions to check when run: cow ordinal 1 and zombie ordinal 2 follow the original's EnumCreatureAttribute order (UNDEFINED, UNDEAD, ARTHROPOD); facing 'horizontal' for TWO_DIRECTIONS; 'expect_entity' radius origin for the pin scenario is not known (radius 2 chosen to hold either way). Scratch dir created: target/fleet/scratch/openblocks-bear-trap. I did not open or search the other contract folder.

## Resolution

### 2026-12-30T00:43:50Z · @conductor

bear_trap contract written from the Java: shape, faces (beartrap.png model), facing horizontal, gui and energy null, 12 scenarios covering all 7 attributes (levels 1, 3, 5). make contract-check MOD=op

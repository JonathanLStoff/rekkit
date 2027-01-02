---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:redstone-target-contract
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Target: contract from the Java

Write the contract for target: the board when powered (1 by 1 by 0.1) and flat when not (1 by 0.1 by 1), surface on top of a solid block, FOUR_DIRECTIONS, the hit strength formula, the 10 tick hold, weak and strong output, the open and close sounds, the arrow drop on close. One scenario per attribute. Do not read the other contract. Done: the file exists and make contract-check is clean for target.

Size: ~40k tokens.
Covers: target
Read first: spec target
Java: BlockTarget#func_149719_a, BlockTarget#onTargetHit, TileEntityTarget#updateRedstone, TileEntityTarget#getTargetRotation
Files: planning/mods/openblocks.contract/target.json

## Comments

### 2026-12-30T00:38:50Z · @test-smith

[test-smith] partial: Target contract written from the Java (9 attributes, 10 scenarios); contract-check flags 7 strength/lamp scenarios as placeholders because the strength is only readable through a vanilla neighbour (wire or lamp), which the checker does not accept.
Files: planning/mods/openblocks.contract/target.json
STATUS: partial. TESTS: 10 scenarios (level 1: 1, level 3: 8 incl. 4 formula points, 1 hold, 1 close-drop; level 4: 1 lamp; level 5: 1 reload), not run (no code yet). E2E: not run (make e2e-gen / DRY_RUN not part of a contract-only step). UNTESTED: sound open/close at volume 0.5 (harness has no audio: a person checks); the board's rotation saving (no step reads an orientation); the powered 1x1x0.1 outline (contract shape covers only the default plate; no step reads a block's outline); arrow failed-collision drop (needs a throwing collision, not reachable by a scenario); weak and strong on all sides (read on one side only). Java facts used: placement FOUR_DIRECTIONS from entity puts the board on the side the player stands on (BlockRotationMode:150-208, Orientation.south of XN_YP = NORTH); board plane z 0..0.1 for that case; bullseye (x+0.5, y+0.55, z) on that plane; strength = 15 - min(15, (int)(d*32)); setStrength resets tickCounter to 10, strength 0 on the 10th tick. The hit scenarios place the target with a player use (not setblock) so its board faces the player, and read the strength through a redstone_wire at [1,1,0] (vanilla power level equals the board's weak power) or a lamp. contract-check reports placeholders for 'arrow at the bullseye', 'arrow 0.25', 'arrow 0.46', 'arrow 0.47', 'strength holds', 'lamp' scenarios and for the hit attribute (checker says a block-state expect_block on a vanilla block cannot change when the block works). The expectations are the Java's numbers and would fail for a block that does nothing (wire power 0 vs 15), so they are not placeholders in substance; the checker's rule needs a mod-owned readout. Decision for the conductor: give the harness a tile-field read (the board's strength) or accept the neighbour readout. Scenario 'enabled exactly when powered' reads the board's NBT key 'active' (SyncableBoolean); the key name is unverified until the port runs. The faces path 'openblocks/textures/models/target.png' is an assumed archive path (make original-assets returned none for openblocks).

## Resolution

### 2026-12-30T00:42:58Z · @conductor

The contract file is written and read by the conductor or the check. What it leaves open (attributes without a scenario, step spelling) is settled with the other writer's file in this step's settle ticket.

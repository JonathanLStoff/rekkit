---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:transport-fan-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
- needs-split
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Contract fan (a)

Write planning/mods/openblocks.contract/fan.json from the Java (BlockFan, TileEntityFan). Scenarios: top-of-solid placement only, box, TESR-only render, redstone power 0-15, push in the cone with at most 0.05 a tick. Done: make contract-check MOD=openblocks clean for fan.

Size: ~40k tokens.
Covers: fan
Read first: spec fan
Java: BlockFan#canPlaceBlockOnSide, TileEntityFan#func_145845_h
Files: planning/mods/openblocks.contract/fan.json

## Comments

### 2026-12-30T00:55:16Z · @test-smith

[test-smith] partial: fan.json not written: the token budget ran out before the file was created. The Java facts are read and the full scenario plan is in target/fleet/progress/openblocks-contract-fan.md, ready to write.
Files: target/fleet/progress/openblocks-contract-fan.md
NOT STARTED as a file: planning/mods/openblocks.contract/fan.json does not exist. Left to do: write it from the plan in the progress file (block fan, shape [3.2,0,3.2,12.8,16,12.8], facing horizontal, faces all openblocks/textures/models/fan.png, gui null, energy null, the 12 attributes with prefixes, 15 scenarios), then run make contract-check MOD=openblocks with VERBOSE=1 and grep for openblocks:fan lines that are not missing-port lines. Java facts verified: BlockFan ctor box and TESR_ONLY, not opaque, canPlaceBlockOnSide = isOnTopOfSolidBlock; TileEntityFan onBlockPlacedBy sets angle from placer head yaw; updateRedstone power from world power input when redstoneActivatedFan, else 15; func_145845_h cone push with apex centre minus cos/sin*1.1 and base at range 10; renderer texture openblocks:textures/models/fan.png; Config.java line 488 recipe iron bars, iron ingot, stone slab. The cone with angle 0 pushes toward -z (angle minus 90 degrees), so the push scenario uses a fan at [0,0,4] and a pig at [0,1,2]. Not verified: the sneak/jump key names and the data path form (Pos[2]); the same assumptions as the elevator report apply. Not run: cargo test, e2e (contract mode).

### 2026-12-30T00:55:17Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T01:03:02Z · @test-smith

[test-smith] done: planning/mods/openblocks.contract/fan.json written from BlockFan and TileEntityFan: 11 attributes, each covered by a scenario; contract-check shows only 'in the contract, not in the port'.
Files: planning/mods/openblocks.contract/fan.json
Result: 15 scenarios, levels 1,3,4,5 as the outline. Velocity cap scenario dropped (decision 18). Not testable by any step: the else-15 branch when redstoneActivatedFan is false (config only, no step sets the config); the blade angle is checked by photo only (min_changed), not by value. Client push (a10) checked in survival with a player tp'd into the cone; the local-client part cannot be told from the server's movement, so it is checked by the position change only. Scenarios use look [yaw, pitch] and summon [x,y,z,id] and expect_photo/diff_from keys as the outline's step style; check with the harness when it exists. Writer B folder not opened.

## Resolution

### 2026-12-30T01:03:02Z · @conductor

planning/mods/openblocks.contract/fan.json written from BlockFan and TileEntityFan: 11 attributes, each covered by a scenario; contract-check shows only 'in the contract, not in the port'.

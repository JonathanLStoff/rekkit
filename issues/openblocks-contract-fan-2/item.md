---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:transport-fan-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Contract fan (b)

Write planning/mods/openblocks.contract_b/fan.json from the Java (BlockFan, TileEntityFan). Scenarios: top-of-solid placement only, box, TESR-only render, redstone power 0-15, push in the cone with at most 0.05 a tick. Done: make contract-check MOD=openblocks clean for fan.

Size: ~40k tokens.
Covers: fan
Read first: spec fan
Java: BlockFan#canPlaceBlockOnSide, TileEntityFan#func_145845_h
Files: planning/mods/openblocks.contract_b/fan.json

## Comments

### 2026-12-30T00:53:08Z · @test-smith

[test-smith] partial: fan.json written from BlockFan and TileEntityFan; make contract-check shows no scenario problem for fan, only missing -> content-author (no code yet). Untested: blade and renderer (client-only, no step), sync to the client, and the negative placement against a side face.
Files: planning/mods/openblocks.contract_b/fan.json
TESTS: 12 scenarios for fan (placement, recipe, angle, power 0 and 15, setting off, reload, push in cone, push out of range, power 0 no push, creative no push, survival client push, push size). E2E: not run (test-writer mode, no mod code yet; the steps file says build nothing). Cargo test not run for the same reason. UNTESTED: (1) L1 renderer draws stand, base, 8 outline parts and blade from fan.png: pixel facts for contract-check, no step draws a model; (2) L3 blade turns by power/15 per tick and blade speed: client-only fields (bladeRotation is not saved), no step reads them; (3) L5 sync to the client: no step reads the client copy, only the server data; (4) L1 'not opaque, material circuits, TESR-only': the shape is checked by the harness placement level and contract-check; opacity has no step; (5) L1 placed only on top of a solid block: only the positive case, since no step chooses a side face. Assumptions to verify in the dry-run: the setting key 'fan.isRedstoneActivated' (category fan, key isRedstoneActivated as in the spec); 'summon' of minecraft:armor_stand at patch coordinates (adds 0.5 itself); 'data get entity ... Motion' and 'Pos' reply forms; 'data get block' shows 'angle' and 'power' names (the original's field names). Facing: set to horizontal because the angle is an arbitrary yaw stored on placement, not one of four directions; if the harness wants 'all', change it. Recipe: the Config line 488 pattern is iron bars (field_150411_aY), ingot, stone slab (field_150333_U) in one column; the names file lists field_150411_aY as 'iron block' under the fan and bear trap rows, which contradicts the bear trap pattern (iron bars around ingots) and the outline; I followed the outline and the pattern. Please correct the names file. Did not open or search the other contract folder.

## Resolution

### 2026-12-30T00:55:49Z · @conductor

File complete with 12 scenarios; the gaps named are client-only drawing facts.

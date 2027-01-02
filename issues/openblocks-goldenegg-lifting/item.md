---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:egg-goldenegg-lift
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-goldenegg-block-2', '@openblocks-carried-block', '@openblocks-goldenegg-contract', '@openblocks-goldenegg-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: goldenegg: lifting blocks and returning or dropping every one

The lift and the drop of the golden egg's blocks. golden_egg_lift.rs: in FLOATING, on about one tick in six and only with egg/pickBlocks on, one random cell in x -10..9, y -1..0, z -10..9 is asked of MagnetWhitelists (crane); an accepted cell is lifted with EntityBlock.create through a fake player and set to no gravity, no air resistance, motion +0.1 a tick, and kept in the egg's list. At FALLING entry and on break, every listed block gets gravity and motion -0.9 and the list is cleared. On unload and server stop every listed block falls and the list is saved as CarriedBlocks; on load each saved one still in the world falls. A lifted block at the build height top falls there. hooks/src/egg/golden_egg_lift.rs: the events it needs (block_entity_tick, on_chunk_unloaded, server_stopping, block_entity_on_load). Lifted blocks are never left floating and never duplicated as items. Done: a float lifts blocks and a fall returns or drops every one, an unload and a server stop leave none floating, and the setting off lifts nothing.

Size: ~120k tokens.
Covers: goldenegg, egg_lift_return
Read first: spec goldenegg: lifting, goldenegg: when it breaks, unloads or stops, Engine features
Java: TileEntityGoldenEgg:70-100, TileEntityGoldenEgg:156-164
Files: mods/openblocks/src/egg/golden_egg_lift.rs, mods/openblocks/hooks/src/egg/golden_egg_lift.rs

## Comments

### 2026-12-31T03:15:13Z · @domain-builder

[domain-builder] partial: lifting and coming down written; not yet proven in the game
Files: mods/openblocks/src/egg/golden_egg_lift.rs, mods/openblocks/hooks/src/egg/golden_egg_lift.rs
Interim report: build 1 (native-050b304-33ff4df87b12) is made, run egg_u1 is still going, no result read yet. Nothing is claimed as passed.

## Resolution

### 2026-12-31T04:40:47Z · @conductor

In e6a6868c7. Every way out of the float gives 279 of 279 full chests back: egg_u8, eg1, and over the void eg8 (counted in place).

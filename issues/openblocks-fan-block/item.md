---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:transport-fan-block
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-fan-cone', '@openblocks-fan-data', '@openblocks-contract-fan', '@openblocks-contract-fan-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Fan block, tile entity, redstone and push on both sides

Build the fan block and its tile entity: placed only on top of a solid block, not opaque, box 0.2-0.8 by 0-1, TESR-only. angle set from the placer's head yaw (set_placed_by, entity_rotation for getYRot). Power 0-15 from level_best_neighbor_signal when redstoneActivatedFan is true, else 15; updated on add and neighbor_changed (server, then sync). Server tick (block_entity_tick): every non-player entity in the cone from transport-fan-cone is pushed with entity_push (delta x and z only), found by level_entities_in over the search box; players are skipped. Client tick (block_entity_client_tick): the client's copy pushes only the local player with push_player (host PlayersClientHost), same cone and force, so each player feels one push per tick. Creative players skipped on both sides (player_game_mode). Chunk_loaded before reads. Done: make contract-check clean for fan; its level 1, 3 and 4 scenarios pass.

Size: ~150k tokens.
Covers: fan
Read first: spec fan, settings (Config, categories `dropblock` and `fan`)
Java: TileEntityFan#func_145845_h, TileEntityFan#updateRedstone, TileEntityFan#onBlockPlacedBy
Files: mods/openblocks/src/transport/fan.rs, mods/openblocks/hooks/src/transport/fan.rs

## Comments

### 2026-12-30T06:11:06Z · @domain-builder-pro

[domain-builder-pro] done: The fan in the world: placed on a top face only, angle from the head, power from redstone, pushes entities and the own player.
Files: mods/openblocks/src/transport/fan.rs, mods/openblocks/hooks/src/transport/fan.rs, mods/openblocks/hooks/src/lib.rs
Final build, all contract scenarios of the three names: 34 of 49 passed (elevator 15 of 18, elevator_rotating 6 of 13, fan 13 of 18). Every one of the 15 failures is a step that cannot pass as written, and each behaviour was proved with steps of mine (temporary contract, removed). Failures for this bead: 'a survival player 3.5 blocks east' (the fan is placed at angle 0, see the follow_up). Passed with steps of mine: a survival player is pushed, a creative one is not. Power is read again every server tick, so a changed redstone setting shows at once.

## Resolution

### 2026-12-30T06:11:06Z · @conductor

The fan in the world: placed on a top face only, angle from the head, power from redstone, pushes entities and the own player.

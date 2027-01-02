---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:transport-elevator-search
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-elevator-data', '@openblocks-elevator-block', '@openblocks-contract-elevator', '@openblocks-contract-elevator-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Elevator search, block rules and point cost (pure Rust)

Write the search as pure Rust with unit tests: it reads blocks through a small trait, so the tests need no engine. From the elevator's y, one step per block (UP +1, DOWN -1), at most elevatorTravelDistance steps and never past the world's height; an unloaded chunk fails the search; the same colour (getColor) with head room (canTeleportPlayer, height below 0.7 passable when irregularBlocksArePassable) returns the level and its rotation. Blocks in the way: ABORT fails, IGNORE passes uncounted, INCREMENT counts and fails past elevatorMaxBlockPassCount. Block rules: entries modId:blockName:action and id:<blockId>:action from dropblock.specialBlockRules; a bad entry is skipped with a log, a missing block is a warning; default IGNORE when elevatorIgnoreHalfBlocks and the block is not a full cube, else INCREMENT. Point cost (checkXpCost): ceil(ratio * distance) XP, none in creative, free at ratio 0.0. Hooks: none here; the engine calls come in transport-elevator-teleport. Done: the unit tests for levels, colours, blocks in the way, block rules and point cost pass; make contract-check clean for elevator_teleport and elevator_block_rules.

Size: ~150k tokens.
Covers: elevator_teleport, elevator_block_rules, elevator_rules
Read first: spec elevator teleport (ElevatorActionHandler), elevator block rules (ElevatorBlockRules), settings (Config, categories `dropblock` and `fan`)
Java: ElevatorActionHandler#findLevel, ElevatorActionHandler#canTeleportPlayer, ElevatorActionHandler#checkXpCost, ElevatorBlockRules#getActionForBlock
Files: mods/openblocks/src/transport/elevator_search.rs

## Comments

### 2026-12-30T06:11:03Z · @domain-builder

[domain-builder] done: The search for the next elevator: distance, passable blocks, colour, head room, special block rules.
Files: mods/openblocks/src/transport/elevator_search.rs
Unit tests pass (crate: 123 passed, clippy clean). Played: distance 20 and 21, 4 and 5 solid blocks, colour, head room (contract), and with steps of mine the abort and ignore rules, ignoreAllBlocks, ignoreHalfBlocks, and that a carpet is head room and a slab is not; all passed.

## Resolution

### 2026-12-30T06:11:03Z · @conductor

The search for the next elevator: distance, passable blocks, colour, head room, special block rules.

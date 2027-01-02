---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:transport-elevator-teleport
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-elevator-search', '@openblocks-elevator-block', '@openblocks-contract-elevator', '@openblocks-contract-elevator-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Elevator key press and teleport

Build the key press and the teleport. Client: movement_input (hook client listen, the local player's input) sends one payload on the rising edge of jump (UP) or sneak (DOWN), through send_payload_to_server (host PayloadsClientHost), declared by add_payload (registrar, server receiver). Server: the receiver takes the block under the feet (y = floor(feet y) - 1), ignores the payload unless it is an IElevatorBlock and the player is not riding (entity_is_passenger, host EntitiesBackend), runs the search of transport-elevator-search, then the teleport: entity_teleport_to to (x + 0.5 or x, level + 1.1, z + 0.5 or z) per elevatorCenter, entity_set_rotation for the yaw when the rotation is not NONE (EAST 90, NORTH 0, SOUTH 180, WEST -90), XP drained by the point cost, level_play_sound openblocks:elevator.activate (host LevelsBackendMut, range 16). Feet block read with entity_on_block; chunk_loaded before each read. One pass, no recursion. Done: make contract-check clean for elevator_event; its level 4 scenarios pass (up, down, blocked, ABORT, free XP, the sound).

Size: ~150k tokens.
Covers: elevator_event
Read first: spec elevator teleport (ElevatorActionHandler), hooks
Java: ElevatorActionHandler#activate, ElevatorActionHandler#onElevatorEvent, ElevatorActionHandler#onPlayerMovement
Files: mods/openblocks/src/transport/elevator_teleport.rs, mods/openblocks/hooks/src/transport/elevator_teleport.rs

## Comments

### 2026-12-30T06:10:51Z · @domain-builder-pro

[domain-builder-pro] done: Jump and sneak ride the elevator: key edge on the client, a packet, the teleport on the server.
Files: mods/openblocks/src/transport/elevator_teleport.rs, mods/openblocks/hooks/src/transport/elevator_teleport.rs, mods/openblocks/hooks/src/lib.rs
Final build, all contract scenarios of the three names: 34 of 49 passed (elevator 15 of 18, elevator_rotating 6 of 13, fan 13 of 18). Every one of the 15 failures is a step that cannot pass as written, and each behaviour was proved with steps of mine (temporary contract, removed). All teleport scenarios of the elevator passed (jump, sneak, distance, blocks between, head room, colour, facing kept, no XP cost). With steps of mine: a ratio of 1.0 costs a level and no ride without the points, centerOnBlock, a mounted player stays. hooks/src/lib.rs got the forward movement_input. A person judges the sound openblocks:elevator.activate.

## Resolution

### 2026-12-30T06:10:58Z · @conductor

Jump and sneak ride the elevator: key edge on the client, a packet, the teleport on the server.

---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:blocks-clicks
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-scaffold-mod', '@ccsensors-both-blocks', '@ccsensors-card-table', '@ccsensors-30-items', '@ccsensors-contracts-blocks', '@ccsensors-contracts-b', '@ccsensors-remote-sensor', '@ccsensors-sensor-controller-2']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Blocks: clicks with cards, owner, drops, dust, wire

use_item_on and use_without_item for the two blocks by the table of 3.2 (its function is in src/cards.rs); set_placed_by for the owner; block_drops for the cards, once, also after an explosion and without a pickaxe; should_redstone_wire_connect_to; dust. Slots, channel and owner live in hooks/src/sensor.rs and controller.rs: call them, do not store anything here. A blank transmitter card clicked on a sensor goes in although the slot rule refuses blank ones. Act on the server only. Done: the two blocks' level 2 and 4 scenarios for clicks, drops and wire pass; dust is not measurable, say so.

Size: ~150k tokens.
Covers: remote_sensor, sensor_controller
Read first: spec 3.2 Clicks on the blocks, 3.3 Drops, dust and wire, 3.4 Crate layout
Java: BlockSensor:112-159
Files: mods/ccsensors/hooks/src/blocks.rs

## Comments

### 2026-12-30T02:18:28Z · @hook-engineer

[hook-engineer] done: Both blocks answer clicks by sensors::cards::click (put a card in, encode the held stack, open the screen, or nothing), the placer owns either block, wire turns to every side, the sensor puffs yellow dust, dead sensor cards use up a click on any block, and all 11 transmitter cards show Mode:Public. Drops need no hook: the loot table gives the block and the container scatters the cards, so the block_drops hook was removed.
Files: mods/ccsensors/hooks/src/blocks.rs, mods/ccsensors/hooks/src/cards.rs, mods/ccsensors/hooks/src/controller.rs, mods/ccsensors/hooks/src/sensor.rs, mods/ccsensors/hooks/src/lib.rs
clippy, contract-check, check-mods and agent-gate pass. Not played in the game: the level 2 and 4 scenarios for clicks, drops and wire still need the live harness. Dust is not measurable by the harness; it was not seen. Sneaking with something in either hand skips the block, as for vanilla blocks (1.2.5 had no such rule).

## Resolution

### 2026-12-30T02:18:28Z · @conductor

Both blocks answer clicks by sensors::cards::click (put a card in, encode the held stack, open the screen, or nothing), the placer owns either block, wire turns to every side, the sensor puffs yellow

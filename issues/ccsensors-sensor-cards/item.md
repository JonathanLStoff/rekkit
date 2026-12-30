---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:items-hooks
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-scaffold-mod', '@ccsensors-30-items', '@ccsensors-card-table', '@ccsensors-blocks-clicks']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Sensor cards swallow the click; transmitter tooltip

With any sensor card but Proximity in hand, a right-click on a block does nothing: neither the sensor nor a chest opens. Only the hand that holds the card counts. Tooltip line Mode:Public on the eleven transmitter cards. Own ids only. Q9 may drop the first half. Done: the 'does not put it in' scenarios pass; no scenario reads a tooltip, say so.

Size: ~70k tokens.
Covers: blank_transmitter_card, red_transmitter_card, purple_transmitter_card, blue_transmitter_card, cyan_transmitter_card, green_transmitter_card, yellow_transmitter_card, white_transmitter_card, orange_transmitter_card, black_transmitter_card, pink_transmitter_card, blank_sensor_card, world_sensor_card, inventory_sensor_card, buildcraft_sensor_card, industrialcraft_sensor_card, forestry_sensor_card, redpower_sensor_card, equivalent_exchange_sensor_card, aps_sensor_card, thaumcraft_sensor_card, proximity_sensor_card, magic_sensor_card
Read first: spec 3.2 Clicks on the blocks, 4.2 Transmitter cards, 3.4 Crate layout
Java: ItemComputerSensorCard#onItemUseFirst
Files: mods/ccsensors/hooks/src/cards.rs

## Comments

### 2026-12-30T02:19:01Z · @conductor

Closed by the lead: done inside ccsensors-blocks-clicks (hooks/src/cards.rs: all 11 transmitter cards show Mode:Public; the blank sensor card and every module card except Proximity use up the click on any block, Magic included until Q8 is decided). clippy -D warnings, contract-check, check-mods and agent-gate pass. Unplayed.

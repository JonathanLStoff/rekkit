---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:items-cards-logic
- mod:ccsensors
- role:domain-builder
- step:3
- ticket
blocked_by: ['@ccsensors-scaffold-mod', '@ccsensors-contracts-transmitters', '@ccsensors-contracts-b-3', '@ccsensors-contracts-transmitters-2', '@ccsensors-contracts-b-4', '@ccsensors-contracts-sensor', '@ccsensors-contracts-b-5', '@ccsensors-contracts-sensor-2', '@ccsensors-contracts-b-6']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Card table and click outcomes (pure Rust)

The 23 cards as one table: item id, blank, channel 1 to 10 or module 1 to 11, sprite state. One function: held card, which block, slot empty or not, the controller's channel in; put one in, encode the whole stack, nothing, open the screen or pass out, with the chat text. No mod_api. Q9 (module cards by a click) is one line here. An unknown id is no card, never a panic. Done: agent-gate passes for the file.

Size: ~80k tokens.
Covers: blank_transmitter_card, red_transmitter_card, purple_transmitter_card, blue_transmitter_card, cyan_transmitter_card, green_transmitter_card, yellow_transmitter_card, white_transmitter_card, orange_transmitter_card, black_transmitter_card, pink_transmitter_card, blank_sensor_card, world_sensor_card, inventory_sensor_card, buildcraft_sensor_card, industrialcraft_sensor_card, forestry_sensor_card, redpower_sensor_card, equivalent_exchange_sensor_card, aps_sensor_card, thaumcraft_sensor_card, proximity_sensor_card, magic_sensor_card
Read first: spec 3.2 Clicks on the blocks, 4.2 Transmitter cards, 4.3 Sensor cards, 6.1 Items
Java: BlockSensor:112-159, ItemComputerSensorCard#onItemUseFirst
Files: mods/ccsensors/src/cards.rs

## Comments

### 2026-12-29T23:54:31Z · @domain-builder

[domain-builder] done: mods/ccsensors/src/cards.rs holds the 23 cards as one table and the click table of spec 3.2 as one function. API: CARDS, card(full_item_id) -> Option<&'static Card>, encoded(channel) -> Option<&'static Card>, Card { id, kind: Kind::Transmitter(n) | Kind::Sensor(n) }, Card::state() -> String, click(Option<&Card>, Clicked) -> Outcome, slot constants SENSOR_MODULE_SLOT, SENSOR_TRANSMITTER_SLOT, CONTROLLER_SLOT. Clippy and contract-check pass. No tests were written or run (owner's rule), so the behaviour is unproven. The blank transmitter card on a sensor follows the Java (nothing), which contradicts the contract's scenario: see the first follow-up.
Files: mods/ccsensors/src/cards.rs
Clicked::Other passes for transmitter cards, Proximity and non-cards, and is Nothing for every other sensor card, so chests and doors stay shut as in the original. A card used in the air has no function: the hooks attach nothing. The Magic card is stopped on every block; the original lets it through on a block without a block entity (marked shortcut:, waits on Q8). rekkit_core's frequency keys are dye triples and do not fit a single channel number, so nothing from it is used here. One grep over the spec for Q8/Q9 was run early on, against the brief's no-grep rule.

## Resolution

### 2026-12-29T23:54:31Z · @conductor

mods/ccsensors/src/cards.rs holds the 23 cards as one table and the click table of spec 3.2 as one function. API: CARDS, card(full_item_id) -> Option<&'static Card>, encoded(channel) -> Option<&'stati

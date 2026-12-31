---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:items-tests-transmitters-1-b
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contracts (B): transmitters-1

Write the 6 files in planning/mods/ccsensors.contract_b/ from the spec and the Java, every outlined attribute with a scenario at its level. Chat shows the channel with a decimal. Only the red card smelts. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~100k tokens.
Covers: obsidian_chip, blank_transmitter_card, red_transmitter_card, purple_transmitter_card, blue_transmitter_card, cyan_transmitter_card
Read first: spec 4.1 Redstone chips, 4.2 Transmitter cards, 3.2 Clicks on the blocks, 7. Recipes
Java: BlockSensor:112-159, ItemWiFiTransmitter#b
Files: planning/mods/ccsensors.contract_b/obsidian_chip.json, planning/mods/ccsensors.contract_b/blank_transmitter_card.json, planning/mods/ccsensors.contract_b/red_transmitter_card.json, planning/mods/ccsensors.contract_b/purple_transmitter_card.json, planning/mods/ccsensors.contract_b/blue_transmitter_card.json, planning/mods/ccsensors.contract_b/cyan_transmitter_card.json

## Comments

### 2026-12-29T23:35:59Z · @test-smith

[test-smith] done: 6 B contracts, 26 scenarios, every outlined attribute covered. Blank transmitter card takes FIVE cobblestone, not four.
Files: planning/mods/ccsensors.contract_b/obsidian_chip.json, planning/mods/ccsensors.contract_b/blank_transmitter_card.json, planning/mods/ccsensors.contract_b/red_transmitter_card.json, planning/mods/ccsensors.contract_b/purple_transmitter_card.json, planning/mods/ccsensors.contract_b/blue_transmitter_card.json, planning/mods/ccsensors.contract_b/cyan_transmitter_card.json
Cobblestone: mod_ccSensors#load (mod_ccSensors.java:182), grid 'A A','BCB','BBB', B = pb.w: 2 + 3 = 5; spec section 7's grid agrees. The covers text keeps the outline's 'four cobblestone'; scenario names and steps use five, and one scenario proves four (bottom middle empty) make nothing. Skipped as told: cargo test, e2e-gen, e2e-mod dry run. Nothing was played in the game. The no-channel check on a controller accepts any channel state other than 0 to 10, as the state's name for 'none' was not given. contract_b files checked only by parsing and by matching covers to the outline.

## Resolution

### 2026-12-29T23:35:59Z · @conductor

6 B contracts, 26 scenarios, every outlined attribute covered. Blank transmitter card takes FIVE cobblestone, not four.

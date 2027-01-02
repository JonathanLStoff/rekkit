---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:items-tests-transmitters-2-b
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contracts (B): transmitters-2

Write the 6 files in planning/mods/ccsensors.contract_b/ from the spec and the Java, every outlined attribute with a scenario at its level. Chat shows the channel with a decimal. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~100k tokens.
Covers: green_transmitter_card, yellow_transmitter_card, white_transmitter_card, orange_transmitter_card, black_transmitter_card, pink_transmitter_card
Read first: spec 4.2 Transmitter cards, 3.2 Clicks on the blocks
Java: BlockSensor:112-159, ItemWiFiTransmitter#b
Files: planning/mods/ccsensors.contract_b/green_transmitter_card.json, planning/mods/ccsensors.contract_b/yellow_transmitter_card.json, planning/mods/ccsensors.contract_b/white_transmitter_card.json, planning/mods/ccsensors.contract_b/orange_transmitter_card.json, planning/mods/ccsensors.contract_b/black_transmitter_card.json, planning/mods/ccsensors.contract_b/pink_transmitter_card.json

## Comments

### 2026-12-29T23:39:14Z · @test-smith

[test-smith] done: Six B contracts (green, yellow, white, orange, black, pink transmitter cards), 24 scenarios; every outlined attribute covered with its exact text.
Files: planning/mods/ccsensors.contract_b/green_transmitter_card.json, planning/mods/ccsensors.contract_b/yellow_transmitter_card.json, planning/mods/ccsensors.contract_b/white_transmitter_card.json, planning/mods/ccsensors.contract_b/orange_transmitter_card.json, planning/mods/ccsensors.contract_b/black_transmitter_card.json, planning/mods/ccsensors.contract_b/pink_transmitter_card.json
Read: BlockSensor click, ItemWiFiTransmitter, mod_ccSensors#load, both tiles' channel methods. The files parse and their covers, sprite, stack and durability match the outline (generator asserts); not played in the game. The coloured cards have no crafting recipe and only meta 1 (red) is registered for smelting, so each file has an extra scenario that a furnace leaves the card and its coal alone. Skipped on the lead's instruction: cargo test, e2e-gen, e2e-mod DRY_RUN. No Java/outline disagreement, no open question.

## Resolution

### 2026-12-29T23:39:14Z · @conductor

Six B contracts (green, yellow, white, orange, black, pink transmitter cards), 24 scenarios; every outlined attribute covered with its exact text.

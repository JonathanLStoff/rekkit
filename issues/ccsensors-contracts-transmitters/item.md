---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:items-tests-transmitters-1-a
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contracts (A): transmitters-1

The 6 files in planning/mods/ccsensors.contract/ are already written from the Java by the spec pass. Check each against the spec and the Java named here, scenario by scenario, and correct what is wrong; add nothing for show. Chat shows the channel with a decimal. Only the red card smelts. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: make contract-check MOD=ccrustsensors OWNER=test-smith has nothing against them and every outlined attribute has a scenario.

Size: ~50k tokens.
Covers: obsidian_chip, blank_transmitter_card, red_transmitter_card, purple_transmitter_card, blue_transmitter_card, cyan_transmitter_card
Read first: spec 4.1 Redstone chips, 4.2 Transmitter cards, 3.2 Clicks on the blocks, 7. Recipes
Java: BlockSensor:112-159, ItemWiFiTransmitter#b
Files: planning/mods/ccsensors.contract/obsidian_chip.json, planning/mods/ccsensors.contract/blank_transmitter_card.json, planning/mods/ccsensors.contract/red_transmitter_card.json, planning/mods/ccsensors.contract/purple_transmitter_card.json, planning/mods/ccsensors.contract/blue_transmitter_card.json, planning/mods/ccsensors.contract/cyan_transmitter_card.json

## Comments

### 2026-12-29T23:32:38Z · @test-smith

[test-smith] done: Audited the 6 A contracts (14 scenarios) against the spec and the Java: sprites, stack sizes (32 cards, 64 chip), durability, recipes, smelting and clicks are right. One correction: the blank card's recipe scenario name said four cobblestone; the Java grid (A A/BCB/BBB) takes five, which its steps already gave.
Files: planning/mods/ccsensors.contract/blank_transmitter_card.json
obsidian_chip is among this ticket's files and was audited, no change. Skipped as the lead asked: e2e-gen, cargo test; e2e-mod DRY_RUN not run either. No scenario has been played. The covers text still says 'four cobblestone' because it must match the outline. channel=0 is both 'no card' and the blank card's channel, so the blank-in-sensor scenario is told apart by its chat line and container check, not by the state.

## Resolution

### 2026-12-29T23:32:38Z · @conductor

Audited the 6 A contracts (14 scenarios) against the spec and the Java: sprites, stack sizes (32 cards, 64 chip), durability, recipes, smelting and clicks are right. One correction: the blank card's r

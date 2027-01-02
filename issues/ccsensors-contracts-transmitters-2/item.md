---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:items-tests-transmitters-2-a
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contracts (A): transmitters-2

The 6 files in planning/mods/ccsensors.contract/ are already written from the Java by the spec pass. Check each against the spec and the Java named here, scenario by scenario, and correct what is wrong; add nothing for show. Chat shows the channel with a decimal. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: make contract-check MOD=ccrustsensors OWNER=test-smith has nothing against them and every outlined attribute has a scenario.

Size: ~50k tokens.
Covers: green_transmitter_card, yellow_transmitter_card, white_transmitter_card, orange_transmitter_card, black_transmitter_card, pink_transmitter_card
Read first: spec 4.2 Transmitter cards, 3.2 Clicks on the blocks
Java: BlockSensor:112-159, ItemWiFiTransmitter#b
Files: planning/mods/ccsensors.contract/green_transmitter_card.json, planning/mods/ccsensors.contract/yellow_transmitter_card.json, planning/mods/ccsensors.contract/white_transmitter_card.json, planning/mods/ccsensors.contract/orange_transmitter_card.json, planning/mods/ccsensors.contract/black_transmitter_card.json, planning/mods/ccsensors.contract/pink_transmitter_card.json

## Comments

### 2026-12-29T23:36:03Z · @test-smith

[test-smith] done: Audited the 6 transmitter card contracts (green, yellow, white, orange, black, pink) against the spec and the Java. All were right; no file changed. 12 scenarios, one per outlined attribute.
Checked in the Java: colour order gives channels 5-10, sprites are channel+16 (#21-#26), stack 32, no durability, tooltip Mode:Public, chat 'Channel Frequency set to:<n>.0' from a double, one card taken per click, no chat from the controller. The coloured cards have no crafting recipe (spec 4.2), so none is in the contracts. make contract-check MOD=ccrustsensors OWNER=test-smith: matches (files only; the scenarios have not been played). Not run: cargo test, e2e-gen and the e2e-mod dry run, on the lead's instruction or because the mod has no content yet. No scenario covers a click on a full slot or the controller's silence: neither is an outlined attribute.

## Resolution

### 2026-12-29T23:36:03Z · @conductor

Audited the 6 transmitter card contracts (green, yellow, white, orange, black, pink) against the spec and the Java. All were right; no file changed. 12 scenarios, one per outlined attribute.

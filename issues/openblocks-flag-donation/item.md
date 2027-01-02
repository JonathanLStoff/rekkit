---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:decor-flag-donation_station-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: flag / donation_station: contract (writer A)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots (the donation station's one slot at (30, 30) and the player inventory at y 90), sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.parts/decor.features.json for these two names. The flag's 16 colours are its states. Done: the two files exist and make contract-check passes for each name.

Size: ~60k tokens.
Covers: flag, donation_station
Read first: spec flag, donation_station
Java: BlockFlag, BlockDonationStation, ContainerDonationStation
Files: planning/mods/openblocks.contract/flag.json, planning/mods/openblocks.contract/donation_station.json

## Comments

### 2026-12-30T01:39:19Z · @test-smith

[test-smith] done: Contract files for flag (10 scenarios) and donation_station (9 scenarios) written from the Java; make contract-check names no scenario problem for either, only 'in the contract, not in the port' and one untested donation attribute (loot setting chance).
Files: planning/mods/openblocks.contract/flag.json, planning/mods/openblocks.contract/donation_station.json
TESTS: 2 contract files, 19 scenarios (flag 10, donation_station 9). E2E: not run (writer A: no code, no game, per brief). UNTESTED (no step can measure it, or the check cannot read it): flag: the selection box and no-collision (the shape field is the harness's level-1 outline check; the scenario sets the three facings by setblock); not opaque; the cloth tint per colour (photo shows a change only); the item list showing all 16 colours and the creative tab; the standing-on-a-flag branch (the 1/16 post is too thin to aim at from steps). Ceiling placement (facing=down) is refused by checkBlock (XN_YN) and has no face choice in steps, so it is not played. donation_station: the label texts (Vanilla / Unknown, mod name, authors 'Mikee,NeverCast,boq,Lyqyd' for OpenBlocks) are checked only as a photo change from an empty screen, the text itself is for a person; the button's text and that clicking does nothing beyond the screen staying open; the piggy's geometry (photo change only); the loot entry (loot.donationStation): no step reads the setting or the chest's chance (the pool weights of dungeonChest and mineshaftCorridor are not counted), so no scenario covers that attribute and contract-check reports it. Flag facing mapping: facing=down is the default state (steps doc) and the wall box; the standing box is facing=up. Flag colour: the item's damage & 15 is the colour (written as openblocks:flag[damage=N]). Writer B's folder was never opened.

## Resolution

### 2026-12-30T01:39:21Z · @conductor

Contract files for flag (10 scenarios) and donation_station (9 scenarios) written from the Java; make contract-check names no scenario problem for either, only 'in the contract, not in the port' and o

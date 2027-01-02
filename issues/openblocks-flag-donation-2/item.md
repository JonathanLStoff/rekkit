---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:decor-flag-donation_station-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: flag / donation_station: contract (writer B)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots (the donation station's one slot at (30, 30) and the player inventory at y 90), sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.parts/decor.features.json for these two names. Done: the two files exist and make contract-check passes for each name.

Size: ~60k tokens.
Covers: flag, donation_station
Read first: spec flag, donation_station
Java: BlockFlag, TileEntityFlag, TileEntityDonationStation
Files: planning/mods/openblocks.contract_b/flag.json, planning/mods/openblocks.contract_b/donation_station.json

## Comments

### 2026-12-30T01:39:17Z · @test-smith

[test-smith] done: Writer B contract files for flag (13 scenarios) and donation_station (6 scenarios, level 1, 3, 5) written from the Java; check_b.py leaves only 'missing: in the contract, not in the port' and attributes no step can measure.
Files: planning/mods/openblocks.contract_b/flag.json, planning/mods/openblocks.contract_b/donation_station.json
TESTS: 19 scenarios added (flag 13, donation_station 6), not run (contract only). E2E: not run (contract-only role, per brief). UNTESTED: flag 'no collision; selection box ...' (no step reads collision or the selection box; the harness shape check covers the outline; shape written from the Java, flag default facing=down). Flag 'not opaque' part (no step reads opacity; the photo scenario covers the drawing only; min_changed 150 and region are a judgement, not from the Java). Flag 'creative tab with 16 colour items' (no step reads the creative tab; the colour cycle covers the 16 states). Donation_station: 'the screen shows the mod name ... authors line' (label text is not readable by any step; the screen-open check is in the slot scenario only); 'no web address is opened ... not ported' (no step can click the button or see a browser); 'Donate button stays at (31,60)... clicking does nothing' (GUI button geometry and clicks are not steps); 'optional loot entry' (Config.java 561-566: the station goes into dungeonChest and mineshaftCorridor when donationStationLoot is on, weight 2, min 1, max 1; the chance depends on vanilla table weights that are not in the Java, so no count can be set to fail under 1 in 1000). Shapes: flag default state [7,0,3,9,16,13] (setblock meta 0 = facing down; the wall branch of setupDimensionsFromCenter, see follow_up). Donation shape = its selection box (0.2..0.8 x, 0.25..0.85 y, 0.2..0.8 z in 1/16 px). Faces: flag pole/cloth and donation piggy are drawn by TESR; the flag's planks_oak icon is not drawn, so it is not named. Recipes: flag crafter uses minecraft:stick and minecraft:white_carpet (the Java says stickWood and any carpet); donation uses minecraft:chest for c:chests/wooden. Hardness: not set in BlockFlag or BlockDonationStation ctors (no contract field). Names: names.md was not needed. Expect_photo thresholds and expect_data regexes follow the steps.md examples; the step syntax was taken from the steps page, not checked by the harness yet.

## Resolution

### 2026-12-30T01:39:17Z · @conductor

Writer B contract files for flag (13 scenarios) and donation_station (6 scenarios, level 1, 3, 5) written from the Java; check_b.py leaves only 'missing: in the contract, not in the port' and attribut

---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:imaginary-glasses-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: pencil, crayon and technicolor glasses: contract (writer B)

Write one contract file per name from the Java (ItemImaginationGlasses, ItemCrayonGlasses): helmet slot, armour material GOLD, render index, stack size, durability, creative entries (16 crayon glasses), the Color default 0, and a scenario per attribute in planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name.

Size: ~50k tokens.
Covers: pencil_glasses, crayon_glasses, technicolor_glasses
Read first: spec pencil_glasses, crayon_glasses, technicolor_glasses
Files: planning/mods/openblocks.contract_b/pencil_glasses.json, planning/mods/openblocks.contract_b/crayon_glasses.json, planning/mods/openblocks.contract_b/technicolor_glasses.json

## Comments

### 2026-12-30T01:50:47Z · @test-smith

[test-smith] done: Writer B contract files for pencil_glasses, crayon_glasses and technicolor_glasses written from the Java; py -3 target/fleet/check_b.py reports only content-author notes (missing in the port) for each name.
Files: D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/pencil_glasses.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/crayon_glasses.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/technicolor_glasses.json
TESTS: contract scenarios only (no Rust). Pencil: 7 scenarios (levels 1, 2, 3 x4, 3 photo, 4 recipe). Crayon: 11 scenarios. Technicolor: 9 scenarios, including two loot scenarios. E2E: not run (builder's stage; no code exists). UNTESTED: crayon 'one per colour (16 in creative)' and the tooltip 'openblocks.misc.color' (a creative list and a tooltip are not read by any step; the registration and Color tag parts are covered). The 'creative tab OpenBlocks' part of the L1 attributes is not read by any step. Sound: none in these items. Armour 2, toughness 0 and durability 77 are the vanilla GOLD helmet values (ArmorMaterial is not in the OpenBlocks Java); durability 77 is set by ItemArmor from the material. Imaginary blocks: the scenarios place openblocks:imaginary[shape=block] and set the saved fields Color and IsInverted with data merge (names from imaginary_block_entity); the view checks need the harness to answer the view per the player wearing the glasses. Worn-look checks are photo diffs (min_changed 20); the texture pixels are the contract check's job. Loot: each loot scenario gives 30 openings of its chest and expects at least one technicolor glasses. The chance per opening is NOT sized: the 1.7.10 dungeon and mineshaft weights are not in the Java read for this brief, and the port uses the 26.4.1 table; the count must be checked against the port's table total weight so that a miss is under 1 in 1000 (the step has no repeat syntax, so each opening is one line). Recipe remainders (pencil and crayon uses minus one, damage 1 left in the crafter slot) depend on the crafter returning the recipe remainder; if the harness's crafter does not, that scenario fails for the crafter, not the mod. Writer A's folder was not opened.

## Resolution

### 2026-12-30T01:50:47Z · @conductor

Writer B contract files for pencil_glasses, crayon_glasses and technicolor_glasses written from the Java; py -3 target/fleet/check_b.py reports only content-author notes (missing in the port) for each

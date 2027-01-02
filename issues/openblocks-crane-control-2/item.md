---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:crane-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: crane_control, crane_backpack: contract (writer B)

Write one contract file per name from the Java, independently of writer A: the same attributes at the same levels as planning/mods/openblocks.features.json (stack size, recipes, creative tab, sprites, the click rules, the chest-only armour, the eight-ingredient recipe). Do not read writer A's files. Done: the files exist and make contract-check passes for each name.

Size: ~70k tokens.
Covers: crane_control, crane_backpack
Read first: spec craneControl (item), craneBackpack (item)
Java: ItemCraneControl#onItemRightClick, ItemCraneBackpack#getArmorModel
Files: planning/mods/openblocks.contract_b/crane_control.json, planning/mods/openblocks.contract_b/crane_backpack.json

## Comments

### 2026-12-30T01:55:58Z · @test-smith

[test-smith] done: Writer B contract files for crane_control (9 scenarios) and crane_backpack (9 scenarios) written from the Java; check_b.py leaves only 'missing in the port' and one uncovered backpack attribute (the collision probes, not measurable).
Files: planning/mods/openblocks.contract_b/crane_control.json, planning/mods/openblocks.contract_b/crane_backpack.json
TESTS: crane_control 9 scenarios + 1 level-2 (right click without backpack makes no magnet); crane_backpack 9 scenarios incl. 1 level-2 (hit wears the worn backpack). Not run: no build, no game, no e2e (as instructed). Did not open or search planning/mods/openblocks.contract/ (the check's output names one of its files for crane_backpack; I did not open it). E2E: not run. FUNCTION NAMES: all Java members were read by name (onItemRightClick is func_77659_a, getMaxItemUseDuration func_77626_a, canHarvestBlock func_150897_b, onArmorTick, isWearingCrane); planning/mods/openblocks.names.md has no crane entries, nothing guessed. UNTESTED (no step can measure, left out): (1) backpack attribute 'with Config.doCraneCollisionCheck on ...': the Java option is not on-line modifiable (base.md crane/doCraneCollisionCheck), so no settings step can turn it on; the probes run only when it is on. The check reports this one. (2) crane_control 'down or up while held by extending or retracting' icons: a photo cannot be taken during a held click; idle, detected and locked icons are tested by a photo scenario. (3) crane_control 'Config.craneShiftControl off: every click flips it': the held click repeats its press every four ticks, so a step cannot read the flip; the shift-on half is tested. (4) creative tab tabOpenBlocks: no step reads a tab. (5) stack size 1 for crane_control: the harness 1_item phase gives one past max; the scenario only gives 2 and counts. (6) four state sprites: the schema has one 'sprite' key per item; the state sprites are named in 'use' and need a list key if the check wants pixels. (7) backpack 'chest slot only': no step tests refusal of another slot. (8) arm follows head yaw and crouch moves the arm: not photographed. (9) death, logout, dimension change release: only removing the backpack is tested. ASSUMED NAMES to match with the port: entity openblocks:player_magnet (the magnet, bead player_magnet); items openblocks:crane_engine, openblocks:crane_magnet, openblocks:beam, openblocks:line (the Java's MetasGeneric.craneEngine, craneMagnet, beam, line). VALUES: armour numbers for the iron material are the 1.7.10 ones (chest 5 points, 240 durability), written only in the 'use' text with armor_slot chest; no armor key, because the port's vanilla iron values may differ and the jar does not hold them. The clamp scenario expects the magnet to fall 9.70 to 9.77 blocks, so the Java's 10.05 overshoot (9.80) fails on purpose. The magnet's height test (crane backpack, 'top the crane length below the head top') is a loose window (0.5 to 1.8 blocks above the player's feet) because the magnet's height is not in the Java outline here. canHarvestBlock: read as 'stone broken by hand drops nothing; with a diamond pickaxe it drops'.

## Resolution

### 2026-12-30T01:55:58Z · @conductor

Writer B contract files for crane_control (9 scenarios) and crane_backpack (9 scenarios) written from the Java; check_b.py leaves only 'missing in the port' and one uncovered backpack attribute (the c

---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-2
labels:
- key:contracts-spells_two-b
- mod:blood_magic
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Contracts of spells_two, writer b

Write planning/mods/blood_magic.contract_b/<id>.json for each id covered, through the generator planning/mods/blood_magic.contract_b/gen_spells_two.py: shape, facing, face sprites, GUI slots, sprite, stack size, durability, from the Java and the spec, and one scenario per attribute of the id at its level (planning/mods/blood_magic.features.json). Screens get photo or expect_photo. Quirks of the original stay and are named in the contract (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 6 ids. Done: contract-check reports nothing about these ids that a contract file can answer. Ids: energy_bazooka, complex_spell_crystal, dynamic_mace, quartz_rod, empty_core, magicales_cable, wooden_brace, stone_brace, projectile_core, self_core, melee_core, tool_core, paradigm_plate, output_spell_cable, input_spell_cable, fire_core, icy_core, gusty_core, earthen_core, cracked_runic_plate, runic_plate, imbued_runic_plate, unattuned_core, offensive_core, defensive_core, environmental_core, power_core, reduction_core, potency_core, obsidian_brace, living_brace, soul_runic_plate.

Size: ~200k tokens.
Covers: energy_bazooka, complex_spell_crystal, dynamic_mace, quartz_rod, empty_core, magicales_cable, wooden_brace, stone_brace, projectile_core, self_core, melee_core, tool_core, paradigm_plate, output_spell_cable, input_spell_cable, fire_core, icy_core, gusty_core, earthen_core, cracked_runic_plate, runic_plate, imbued_runic_plate, unattuned_core, offensive_core, defensive_core, environmental_core, power_core, reduction_core, potency_core, obsidian_brace, living_brace, soul_runic_plate
Read first: spec blood_magic: block registry (blocks part), blood_magic: item registry (slice: items), Simple spells (common/spell/simple), Complex spells (common/spell/complex, api/spell), Table block meta (common/tileEntity TESpell*Block getters, meta read from the world)
Files: planning/mods/blood_magic.contract_b/gen_spells_two.py

## Comments

### 2026-12-28T20:19:46Z · @test-smith

[test-smith] done: Writer B wrote 32 item contracts of spells_two (29 base items, complex_spell_crystal, energy_bazooka, dynamic_mace) with 64 scenarios into planning/mods/blood_magic.contract_b/, via target/bm_tmp/gen_spells_two_b.py.
Files: target/bm_tmp/gen_spells_two_b.py, planning/mods/blood_magic.contract_b/quartz_rod.json (and the other 31 ids of the ticket, same folder)
TESTS: 64 scenarios added (2 per id: max stack or stack check by give count 65 or 2 with expect_slot; sprite by hold and photo held). E2E: not run (contract writer only, no code). UNTESTED: energy_bazooka 20000 LP per shot (creative skips the syphon, no step sets a soul network LP); energy_bazooka damage 12 (projectile damage not exposed); energy_bazooka max damage 250 (inventory dump shows damage only); energy_bazooka sneak toggle (sneak not in this writer's step list); complex_spell_crystal use/link (needs paradigm block and network); dynamic_mace use and dig (features say L3 not read). Sprites are judged by photo, not by an automatic check. Doubtful readings: the brief's meta numbers are wrong for 20 base items. Java meta is the ITEM_NAMES index (ItemComponents.java:17-51, clamped at :75-76, :81), so tool_core is 26, paradigm_plate 8, output_spell_cable 9, living_brace 31, soul_runic_plate 30, and so on; the contracts use the Java index. dynamic_mace max stack is 1 (ItemSpellMultiTool.java:39), not null as the brief says. contract_check --contract planning/mods/blood_magic.contract_b reports only 'features.json is missing', though the file exists at planning/mods/blood_magic.features.json and the generator reads it.

## Resolution

### 2026-12-28T20:19:46Z · @conductor

Writer B wrote 32 item contracts of spells_two (29 base items, complex_spell_crystal, energy_bazooka, dynamic_mace) with 64 scenarios into planning/mods/blood_magic.contract_b/, via target/bm_tmp/gen_

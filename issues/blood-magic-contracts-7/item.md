---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-2
labels:
- key:contracts-spells_two-a
- mod:blood_magic
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
---

# blood_magic: Contracts of spells_two, writer a

Write planning/mods/blood_magic.contract/<id>.json for each id covered, through the generator mods/blood_magic/gen_contracts_spells_two.py: shape, facing, face sprites, GUI slots, sprite, stack size, durability, from the Java and the spec, and one scenario per attribute of the id at its level (planning/mods/blood_magic.features.json). Screens get photo or expect_photo. Quirks of the original stay and are named in the contract (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 6 ids. Done: contract-check reports nothing about these ids that a contract file can answer. Ids: energy_bazooka, complex_spell_crystal, dynamic_mace, quartz_rod, empty_core, magicales_cable, wooden_brace, stone_brace, projectile_core, self_core, melee_core, tool_core, paradigm_plate, output_spell_cable, input_spell_cable, fire_core, icy_core, gusty_core, earthen_core, cracked_runic_plate, runic_plate, imbued_runic_plate, unattuned_core, offensive_core, defensive_core, environmental_core, power_core, reduction_core, potency_core, obsidian_brace, living_brace, soul_runic_plate.

Size: ~200k tokens.
Covers: energy_bazooka, complex_spell_crystal, dynamic_mace, quartz_rod, empty_core, magicales_cable, wooden_brace, stone_brace, projectile_core, self_core, melee_core, tool_core, paradigm_plate, output_spell_cable, input_spell_cable, fire_core, icy_core, gusty_core, earthen_core, cracked_runic_plate, runic_plate, imbued_runic_plate, unattuned_core, offensive_core, defensive_core, environmental_core, power_core, reduction_core, potency_core, obsidian_brace, living_brace, soul_runic_plate
Read first: spec blood_magic: block registry (blocks part), blood_magic: item registry (slice: items), Simple spells (common/spell/simple), Complex spells (common/spell/complex, api/spell), Table block meta (common/tileEntity TESpell*Block getters, meta read from the world)
Files: mods/blood_magic/gen_contracts_spells_two.py

## Comments

### 2026-12-28T20:21:21Z · @test-smith

[test-smith] partial: Writer A: 32 contracts for spells_two written to planning/mods/blood_magic.contract/ (29 crafting components, complex spell crystal, dynamic mace, energy bazooka). 32 scenarios. Sprites and the mace's use are not testable by the current steps and stay flagged by contract-check.
Files: target/bm_tmp/gen_spells_two_a.py, planning/mods/blood_magic.contract/quartz_rod.json, planning/mods/blood_magic.contract/empty_core.json, planning/mods/blood_magic.contract/magicales_cable.json, planning/mods/blood_magic.contract/wooden_brace.json, planning/mods/blood_magic.contract/stone_brace.json, planning/mods/blood_magic.contract/projectile_core.json, planning/mods/blood_magic.contract/self_core.json, planning/mods/blood_magic.contract/melee_core.json, planning/mods/blood_magic.contract/tool_core.json, planning/mods/blood_magic.contract/paradigm_plate.json, planning/mods/blood_magic.contract/output_spell_cable.json, planning/mods/blood_magic.contract/input_spell_cable.json, planning/mods/blood_magic.contract/fire_core.json, planning/mods/blood_magic.contract/icy_core.json, planning/mods/blood_magic.contract/gusty_core.json, planning/mods/blood_magic.contract/earthen_core.json, planning/mods/blood_magic.contract/cracked_runic_plate.json, planning/mods/blood_magic.contract/runic_plate.json, planning/mods/blood_magic.contract/imbued_runic_plate.json, planning/mods/blood_magic.contract/unattuned_core.json, planning/mods/blood_magic.contract/offensive_core.json, planning/mods/blood_magic.contract/defensive_core.json, planning/mods/blood_magic.contract/environmental_core.json, planning/mods/blood_magic.contract/power_core.json, planning/mods/blood_magic.contract/reduction_core.json, planning/mods/blood_magic.contract/potency_core.json, planning/mods/blood_magic.contract/obsidian_brace.json, planning/mods/blood_magic.contract/living_brace.json, planning/mods/blood_magic.contract/soul_runic_plate.json, planning/mods/blood_magic.contract/complex_spell_crystal.json, planning/mods/blood_magic.contract/dynamic_mace.json, planning/mods/blood_magic.contract/energy_bazooka.json
TESTS: 32 scenarios (29 components, 1 crystal, 2 bazooka). E2E: not run (writer task; contract-check only). Generator is at target/bm_tmp/gen_spells_two_a.py per the lead's instruction; the brief named mods/blood_magic/gen_contracts_spells_two.py, not used. Never opened writer B's blood_magic.contract_b folder. UNTESTED: sprite of all 32 (icon is a pixel compare; no step reads an icon; contract-check flags it); durability 250 of energy_bazooka (no step reads item damage, 250 shots not practical); damage 12 of energy_bazooka (no step reads a mob's health change from a shot the harness cannot aim); dynamic_mace 'not read' and its level-2 use (tool paradigm effects not read in this ticket). Doubtful: the stack scenarios read the horizon-ctl inventory reply as JSON with a "count" key (format not read; a miss shows as a failure); energy bazooka LP scenario is >= 20000 not == because EnergyItems upkeep may also draw LP, and survival mode is required (creative skips the syphon, EnergyBazooka.java:66). Java readings: ItemComponents ITEM_NAMES index is the meta (ItemComponents.java:17-51, :88), max stack 64 (:56), sprite baseItem<name> (:66). Bazooka: setMaxDamage 250 (:29), energy used 20000 (:30), damage 12 (:31), fire every 150 ticks (:73), knockback 3.0 (:77).

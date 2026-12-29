---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-2
labels:
- key:contracts-rituals-a
- mod:blood_magic
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Contracts of rituals, writer a

Write planning/mods/blood_magic.contract/<id>.json for each id covered, through the generator mods/blood_magic/gen_contracts_rituals.py: shape, facing, face sprites, GUI slots, sprite, stack size, durability, from the Java and the spec, and one scenario per attribute of the id at its level (planning/mods/blood_magic.features.json). Screens get photo or expect_photo. Quirks of the original stay and are named in the contract (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 6 ids. Done: contract-check reports nothing about these ids that a contract file can answer. Ids: ritual_stone, master_ritual_stone, imperfect_ritual_stone, schematic_saver, elemental_inscription_tool_water, elemental_inscription_tool_fire, elemental_inscription_tool_earth, elemental_inscription_tool_air, elemental_inscription_tool_dusk, elemental_inscription_tool_dawn, ritual_diviner, ritual_dismantler, input_routing_focus, weak_activation_crystal, awakened_activation_crystal, creative_activation_crystal, default_output_routing_focus, output_routing_focus_moditem, output_routing_focus_ignore_meta, output_routing_focus_matchnbt, output_routing_focus_global.

Size: ~200k tokens.
Covers: ritual_stone, master_ritual_stone, imperfect_ritual_stone, schematic_saver, elemental_inscription_tool_water, elemental_inscription_tool_fire, elemental_inscription_tool_earth, elemental_inscription_tool_air, elemental_inscription_tool_dusk, elemental_inscription_tool_dawn, ritual_diviner, ritual_dismantler, input_routing_focus, weak_activation_crystal, awakened_activation_crystal, creative_activation_crystal, default_output_routing_focus, output_routing_focus_moditem, output_routing_focus_ignore_meta, output_routing_focus_matchnbt, output_routing_focus_global
Read first: spec blood_magic: block registry (blocks part), blood_magic: item registry (slice: items), Framework, Registration table (`AlchemicalWizardry#initRituals`, costs from `BloodMagicConfiguration#syncConfig`)
Java: AlchemicalWizardry#initRituals
Files: mods/blood_magic/gen_contracts_rituals.py

## Comments

### 2026-12-28T19:09:01Z · @test-smith

[test-smith] partial: 21 contract files (writer a) written by mods/blood_magic/gen_contracts_rituals.py; all JSON valid; contract-check shows no format errors for them; several attributes left untested (listed in notes).
Files: mods/blood_magic/gen_contracts_rituals.py, planning/mods/blood_magic.contract/ritual_stone.json, planning/mods/blood_magic.contract/master_ritual_stone.json, planning/mods/blood_magic.contract/imperfect_ritual_stone.json, planning/mods/blood_magic.contract/schematic_saver.json, planning/mods/blood_magic.contract/elemental_inscription_tool_water.json, planning/mods/blood_magic.contract/elemental_inscription_tool_fire.json, planning/mods/blood_magic.contract/elemental_inscription_tool_earth.json, planning/mods/blood_magic.contract/elemental_inscription_tool_air.json, planning/mods/blood_magic.contract/elemental_inscription_tool_dusk.json, planning/mods/blood_magic.contract/elemental_inscription_tool_dawn.json, planning/mods/blood_magic.contract/ritual_diviner.json, planning/mods/blood_magic.contract/ritual_dismantler.json, planning/mods/blood_magic.contract/input_routing_focus.json, planning/mods/blood_magic.contract/weak_activation_crystal.json, planning/mods/blood_magic.contract/awakened_activation_crystal.json, planning/mods/blood_magic.contract/creative_activation_crystal.json, planning/mods/blood_magic.contract/default_output_routing_focus.json, planning/mods/blood_magic.contract/output_routing_focus_moditem.json, planning/mods/blood_magic.contract/output_routing_focus_ignore_meta.json, planning/mods/blood_magic.contract/output_routing_focus_matchnbt.json, planning/mods/blood_magic.contract/output_routing_focus_global.json
ids done: all 21. Data keys (master_ritual_stone, as the coordinator's test interface): Ritual, Owner, Active, Cooldown, Reagents, Facing. Diviner and dismantler custom_data keys (my choice, not from the interface): ritual, direction, stored, displacement. Imperfect stone and schematic saver: no data keys. LP via /bloodmagic network set|get @s; binding via /bloodmagic bind (SubCommandBind not read, syntax assumed). Vanilla ids: water minecraft:water (field_150355_j); field_150402_ci -> minecraft:zombie_head (skull, vanilla order, not confirmed); field_150368_y -> minecraft:lapis_block; field_150357_h -> minecraft:bedrock (vanilla 1.7.10 order, not read in the Java). Air scribe tool is ScribeTool(4) (AirScribeTool ctor read). Water ritual layout from spec AW001: [-1,0,1],[-1,0,-1],[1,0,-1],[1,0,1] meta 1. Quirks: scribe tools charge durability only, not LP (RitualStone#func_149727_a; the LP wording of the 6 tools contradicts it, the scenario asserts LP unchanged); imperfect stone water and zombie return true, night and resistance return false (the brief said false in every case); schematic saver rightClickBlock writes a JSON file to config/BloodMagic/schematics/, it does not set the save area. Block-state spelling blood_magic:ritual_stone[meta=N] and the @s selector in /bloodmagic network are assumptions to confirm in the port. Sprites (L2 attributes) left to contract-check pixel compare as the coordinator said. I did not open blood_magic.contract_b.

## Resolution

### 2026-12-28T19:29:47Z · @conductor

Both writers' contracts written, all 116 differences settled against the Java, merged. Scenarios not run in game yet.

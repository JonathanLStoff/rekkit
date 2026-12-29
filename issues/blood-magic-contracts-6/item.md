---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-2
labels:
- key:contracts-spells_one-b
- mod:blood_magic
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Contracts of spells_one, writer b

Write planning/mods/blood_magic.contract_b/<id>.json for each id covered, through the generator planning/mods/blood_magic.contract_b/gen_spells_one.py: shape, facing, face sprites, GUI slots, sprite, stack size, durability, from the Java and the spec, and one scenario per attribute of the id at its level (planning/mods/blood_magic.features.json). Screens get photo or expect_photo. Quirks of the original stay and are named in the contract (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 6 ids. Done: contract-check reports nothing about these ids that a contract file can answer. Ids: spell_table, spell_conduit, particle_generator, self_augmentator, melee_aggregator, tool_forger, unstable_spell_empowerer, standard_spell_empowerer, reinforced_spell_empowerer, imbued_spell_empowerer, demonic_spell_empowerer, unstable_spell_dampener, standard_spell_dampener, reinforced_spell_dampener, imbued_spell_dampener, demonic_spell_dampener, unstable_spell_augmentor, standard_spell_augmentor, reinforced_spell_augmentor, imbued_spell_augmentor, demonic_spell_augmentor, default_spell_modifier, offensive_spell_modifier, defensive_spell_modifier, environmental_spell_modifier, crucible_of_fire, ice_maker, wind_generator, earth_former, energy_blaster.

Size: ~200k tokens.
Covers: spell_table, spell_conduit, particle_generator, self_augmentator, melee_aggregator, tool_forger, unstable_spell_empowerer, standard_spell_empowerer, reinforced_spell_empowerer, imbued_spell_empowerer, demonic_spell_empowerer, unstable_spell_dampener, standard_spell_dampener, reinforced_spell_dampener, imbued_spell_dampener, demonic_spell_dampener, unstable_spell_augmentor, standard_spell_augmentor, reinforced_spell_augmentor, imbued_spell_augmentor, demonic_spell_augmentor, default_spell_modifier, offensive_spell_modifier, defensive_spell_modifier, environmental_spell_modifier, crucible_of_fire, ice_maker, wind_generator, earth_former, energy_blaster
Read first: spec blood_magic: block registry (blocks part), blood_magic: item registry (slice: items), Simple spells (common/spell/simple), Complex spells (common/spell/complex, api/spell), Table block meta (common/tileEntity TESpell*Block getters, meta read from the world)
Files: planning/mods/blood_magic.contract_b/gen_spells_one.py

## Comments

### 2026-12-28T19:36:33Z · @test-smith

[test-smith] partial: Writer B contracts for the 30 spells_one ids written (all JSON valid); attribute-level scenarios are only placement existence plus one energy blaster start check, the rest are open.
Files: planning/mods/blood_magic.contract_b/spell_table.json, planning/mods/blood_magic.contract_b/spell_conduit.json, planning/mods/blood_magic.contract_b/particle_generator.json, planning/mods/blood_magic.contract_b/self_augmentator.json, planning/mods/blood_magic.contract_b/melee_aggregator.json, planning/mods/blood_magic.contract_b/tool_forger.json, planning/mods/blood_magic.contract_b/unstable_spell_empowerer.json, planning/mods/blood_magic.contract_b/standard_spell_empowerer.json, planning/mods/blood_magic.contract_b/reinforced_spell_empowerer.json, planning/mods/blood_magic.contract_b/imbued_spell_empowerer.json, planning/mods/blood_magic.contract_b/demonic_spell_empowerer.json, planning/mods/blood_magic.contract_b/unstable_spell_dampener.json, planning/mods/blood_magic.contract_b/standard_spell_dampener.json, planning/mods/blood_magic.contract_b/reinforced_spell_dampener.json, planning/mods/blood_magic.contract_b/imbued_spell_dampener.json, planning/mods/blood_magic.contract_b/demonic_spell_dampener.json, planning/mods/blood_magic.contract_b/unstable_spell_augmentor.json, planning/mods/blood_magic.contract_b/standard_spell_augmentor.json, planning/mods/blood_magic.contract_b/reinforced_spell_augmentor.json, planning/mods/blood_magic.contract_b/imbued_spell_augmentor.json, planning/mods/blood_magic.contract_b/demonic_spell_augmentor.json, planning/mods/blood_magic.contract_b/default_spell_modifier.json, planning/mods/blood_magic.contract_b/offensive_spell_modifier.json, planning/mods/blood_magic.contract_b/defensive_spell_modifier.json, planning/mods/blood_magic.contract_b/environmental_spell_modifier.json, planning/mods/blood_magic.contract_b/crucible_of_fire.json, planning/mods/blood_magic.contract_b/ice_maker.json, planning/mods/blood_magic.contract_b/wind_generator.json, planning/mods/blood_magic.contract_b/earth_former.json, planning/mods/blood_magic.contract_b/energy_blaster.json, target/bm_tmp/gen_spells_one_b.py, target/fleet/progress/blood-magic-contracts-6.md
TESTS: n/a (contracts only). E2E: not run (never run a game). UNTESTED: every L3 attribute of the spell_table, paradigm, enhancer, modifier, effect and conduit ids, and energy blaster's 150 LP and 50 LP/100 ticks, has no scenario: each needs the Blank Spell item id (not in features.json items) or the conduit/block data names, and the cost expect_values need the charging method read (getDefaultCost per class, spell energy methods, EnergyBlast). Only placement (block registers) and blaster durability start are proven. Faces: sprite not read for spell blocks (faces all null). Java read: SpellParadigm#getTotalCost (56-67), SpellParadigm#getDefaultCost (69), TESpellEnhancementBlock#applySpellChange (11-29) and #getLimit (57-93): meta 0-4 limit 1-5, 5-9 limit 1-5, 10-14 limit 1-5, default 0. Ticket and writer-B folder: the brief in the outline was cut at 12k tokens (the ticket is too big; conductor should split). Generator placed in target/bm_tmp per the conductor's bead instruction, not planning/mods/. Not read: writer A's folder or progress.

## Resolution

### 2026-12-28T19:54:26Z · @conductor

Placeholders replaced by real casts, both writers' facts agree, merged. Without a scenario: energy_blaster (needs sneak), tool_forger, spell_table spells, several modifiers. Not run in game.

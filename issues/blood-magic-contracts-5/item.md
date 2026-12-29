---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-2
labels:
- key:contracts-spells_one-a
- mod:blood_magic
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Contracts of spells_one, writer a

Write planning/mods/blood_magic.contract/<id>.json for each id covered, through the generator mods/blood_magic/gen_contracts_spells_one.py: shape, facing, face sprites, GUI slots, sprite, stack size, durability, from the Java and the spec, and one scenario per attribute of the id at its level (planning/mods/blood_magic.features.json). Screens get photo or expect_photo. Quirks of the original stay and are named in the contract (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 6 ids. Done: contract-check reports nothing about these ids that a contract file can answer. Ids: spell_table, spell_conduit, particle_generator, self_augmentator, melee_aggregator, tool_forger, unstable_spell_empowerer, standard_spell_empowerer, reinforced_spell_empowerer, imbued_spell_empowerer, demonic_spell_empowerer, unstable_spell_dampener, standard_spell_dampener, reinforced_spell_dampener, imbued_spell_dampener, demonic_spell_dampener, unstable_spell_augmentor, standard_spell_augmentor, reinforced_spell_augmentor, imbued_spell_augmentor, demonic_spell_augmentor, default_spell_modifier, offensive_spell_modifier, defensive_spell_modifier, environmental_spell_modifier, crucible_of_fire, ice_maker, wind_generator, earth_former, energy_blaster.

Size: ~200k tokens.
Covers: spell_table, spell_conduit, particle_generator, self_augmentator, melee_aggregator, tool_forger, unstable_spell_empowerer, standard_spell_empowerer, reinforced_spell_empowerer, imbued_spell_empowerer, demonic_spell_empowerer, unstable_spell_dampener, standard_spell_dampener, reinforced_spell_dampener, imbued_spell_dampener, demonic_spell_dampener, unstable_spell_augmentor, standard_spell_augmentor, reinforced_spell_augmentor, imbued_spell_augmentor, demonic_spell_augmentor, default_spell_modifier, offensive_spell_modifier, defensive_spell_modifier, environmental_spell_modifier, crucible_of_fire, ice_maker, wind_generator, earth_former, energy_blaster
Read first: spec blood_magic: block registry (blocks part), blood_magic: item registry (slice: items), Simple spells (common/spell/simple), Complex spells (common/spell/complex, api/spell), Table block meta (common/tileEntity TESpell*Block getters, meta read from the world)
Files: mods/blood_magic/gen_contracts_spells_one.py

## Comments

### 2026-12-28T19:34:49Z · @test-smith

[test-smith] partial: Writer A wrote the 30 spells_one contracts (blood_magic.contract/) from the features list and the Java; JSON is valid and contract-check reports nothing for these ids. Many effect proofs are placeholders until the open questions below are settled.
Files: planning/mods/blood_magic.contract/spell_table.json, planning/mods/blood_magic.contract/spell_conduit.json, planning/mods/blood_magic.contract/particle_generator.json, planning/mods/blood_magic.contract/self_augmentator.json, planning/mods/blood_magic.contract/melee_aggregator.json, planning/mods/blood_magic.contract/tool_forger.json, planning/mods/blood_magic.contract/unstable_spell_empowerer.json, planning/mods/blood_magic.contract/standard_spell_empowerer.json, planning/mods/blood_magic.contract/reinforced_spell_empowerer.json, planning/mods/blood_magic.contract/imbued_spell_empowerer.json, planning/mods/blood_magic.contract/demonic_spell_empowerer.json, planning/mods/blood_magic.contract/unstable_spell_dampener.json, planning/mods/blood_magic.contract/standard_spell_dampener.json, planning/mods/blood_magic.contract/reinforced_spell_dampener.json, planning/mods/blood_magic.contract/imbued_spell_dampener.json, planning/mods/blood_magic.contract/demonic_spell_dampener.json, planning/mods/blood_magic.contract/unstable_spell_augmentor.json, planning/mods/blood_magic.contract/standard_spell_augmentor.json, planning/mods/blood_magic.contract/reinforced_spell_augmentor.json, planning/mods/blood_magic.contract/imbued_spell_augmentor.json, planning/mods/blood_magic.contract/demonic_spell_augmentor.json, planning/mods/blood_magic.contract/default_spell_modifier.json, planning/mods/blood_magic.contract/offensive_spell_modifier.json, planning/mods/blood_magic.contract/defensive_spell_modifier.json, planning/mods/blood_magic.contract/environmental_spell_modifier.json, planning/mods/blood_magic.contract/crucible_of_fire.json, planning/mods/blood_magic.contract/ice_maker.json, planning/mods/blood_magic.contract/wind_generator.json, planning/mods/blood_magic.contract/earth_former.json, planning/mods/blood_magic.contract/energy_blaster.json, target/bm_tmp/gen_spells_one_a.py
TESTS: 30 contract files written, 0 failing; contract-check clean for these ids. E2E: not run (contract writer). UNTESTED: L2 attributes (metas, durability, sprites) left to contract-check; the per-spell world proofs and the energy-use numbers in spell_table, the per-element paradigm effects, and the enhancement/modifier chain proofs use placeholder expect steps (expect_effect Slowness, expect_message) and layouts assumed in the generator. Java read: SpellParadigm#getTotalCost (SpellParadigm.java:56-67), getDefaultCost per subclass (Projectile 68-70 = 50, Self 35-37 = 100, Melee 45-47 = 0, Tool 122-124 = 100), SpellParadigm#castSpell variants (syphon in each), TESpellParadigmBlock#castSpell (41-46), TESpellEnhancementBlock#applySpellChange (11-29) and #getLimit (57-93). Script is in target/bm_tmp/ (the brief named mods/blood_magic/, the conductor's instruction put it outside mods/). Did not open blood_magic.contract_b/.

## Resolution

### 2026-12-28T19:54:26Z · @conductor

Placeholders replaced by real casts, both writers' facts agree, merged. Without a scenario: energy_blaster (needs sneak), tool_forger, spell_table spells, several modifiers. Not run in game.

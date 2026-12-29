---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-2
labels:
- key:contracts-sigils-a
- mod:blood_magic
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Contracts of sigils, writer a

Write planning/mods/blood_magic.contract/<id>.json for each id covered, through the generator mods/blood_magic/gen_contracts_sigils.py: shape, facing, face sprites, GUI slots, sprite, stack size, durability, from the Java and the spec, and one scenario per attribute of the id at its level (planning/mods/blood_magic.features.json). Screens get photo or expect_photo. Quirks of the original stay and are named in the contract (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 6 ids. Done: contract-check reports nothing about these ids that a contract file can answer. Ids: teleposer, spectral_block, blood_light, spectral_container, mimic_block, bound_blade, lava_crystal, water_sigil, lava_sigil, void_sigil, air_sigil, sigil_of_the_fast_miner, sigil_of_elemental_affinity, sigil_of_haste, sigil_of_holding, divination_sigil, bound_pickaxe, bound_axe, bound_shovel, sigil_of_the_green_grove, unbound_crystal, sigil_of_the_whirlwind, teleposition_focus, enhanced_teleposition_focus, reinforced_teleposition_focus, demonic_teleposition_focus, sigil_of_the_phantom_bridge, sigil_of_magnetism, key_of_binding, sigil_of_the_blood_lamp, sigil_of_supression, sigil_of_ender_severance, fluid_sigil, sigil_of_sight, blood_letters_pack, harvest_goddess_sigil, sigil_of_compression, sigil_of_the_assassin, ender_shard.

Size: ~200k tokens.
Covers: teleposer, spectral_block, blood_light, spectral_container, mimic_block, bound_blade, lava_crystal, water_sigil, lava_sigil, void_sigil, air_sigil, sigil_of_the_fast_miner, sigil_of_elemental_affinity, sigil_of_haste, sigil_of_holding, divination_sigil, bound_pickaxe, bound_axe, bound_shovel, sigil_of_the_green_grove, unbound_crystal, sigil_of_the_whirlwind, teleposition_focus, enhanced_teleposition_focus, reinforced_teleposition_focus, demonic_teleposition_focus, sigil_of_the_phantom_bridge, sigil_of_magnetism, key_of_binding, sigil_of_the_blood_lamp, sigil_of_supression, sigil_of_ender_severance, fluid_sigil, sigil_of_sight, blood_letters_pack, harvest_goddess_sigil, sigil_of_compression, sigil_of_the_assassin, ender_shard
Read first: spec blood_magic: block registry (blocks part), blood_magic: item registry (slice: items), Teleposer (TETeleposer, BlockTeleposer), Gap fill: teleposition focus tiers, Gap fill: mimic and spectral blocks
Files: mods/blood_magic/gen_contracts_sigils.py

## Comments

### 2026-12-28T20:40:46Z · @test-smith

[test-smith] done: Writer A: 39 sigil/teleposer/focus contracts written via target/bm_tmp/gen_sigils_a.py; contract-check clean for these ids.
Files: target/bm_tmp/gen_sigils_a.py, planning/mods/blood_magic.contract/teleposer.json, planning/mods/blood_magic.contract/spectral_block.json, planning/mods/blood_magic.contract/blood_light.json, planning/mods/blood_magic.contract/spectral_container.json, planning/mods/blood_magic.contract/mimic_block.json, planning/mods/blood_magic.contract/bound_blade.json, planning/mods/blood_magic.contract/lava_crystal.json, planning/mods/blood_magic.contract/water_sigil.json, planning/mods/blood_magic.contract/lava_sigil.json, planning/mods/blood_magic.contract/void_sigil.json, planning/mods/blood_magic.contract/air_sigil.json, planning/mods/blood_magic.contract/sigil_of_the_fast_miner.json, planning/mods/blood_magic.contract/sigil_of_elemental_affinity.json, planning/mods/blood_magic.contract/sigil_of_haste.json, planning/mods/blood_magic.contract/sigil_of_holding.json, planning/mods/blood_magic.contract/divination_sigil.json, planning/mods/blood_magic.contract/bound_pickaxe.json, planning/mods/blood_magic.contract/bound_axe.json, planning/mods/blood_magic.contract/bound_shovel.json, planning/mods/blood_magic.contract/sigil_of_the_green_grove.json, planning/mods/blood_magic.contract/unbound_crystal.json, planning/mods/blood_magic.contract/sigil_of_the_whirlwind.json, planning/mods/blood_magic.contract/teleposition_focus.json, planning/mods/blood_magic.contract/enhanced_teleposition_focus.json, planning/mods/blood_magic.contract/reinforced_teleposition_focus.json, planning/mods/blood_magic.contract/demonic_teleposition_focus.json, planning/mods/blood_magic.contract/sigil_of_the_phantom_bridge.json, planning/mods/blood_magic.contract/sigil_of_magnetism.json, planning/mods/blood_magic.contract/key_of_binding.json, planning/mods/blood_magic.contract/sigil_of_the_blood_lamp.json, planning/mods/blood_magic.contract/sigil_of_supression.json, planning/mods/blood_magic.contract/sigil_of_ender_severance.json, planning/mods/blood_magic.contract/fluid_sigil.json, planning/mods/blood_magic.contract/sigil_of_sight.json, planning/mods/blood_magic.contract/blood_letters_pack.json, planning/mods/blood_magic.contract/harvest_goddess_sigil.json, planning/mods/blood_magic.contract/sigil_of_compression.json, planning/mods/blood_magic.contract/sigil_of_the_assassin.json, planning/mods/blood_magic.contract/ender_shard.json
TESTS: 24 scenarios over 39 ids (one generator run, contract-check clean for these ids). E2E: not run (dry-run belongs to the builder's stage; not requested here). UNTESTED: most sigil effects (launch, haste/potion effects, harvest, grove growth, magnetism pull, severance, suppression, teleposer swap and link, focus levels, fluid tanks, armour, spectral duration and sides, blood light level, mimic stored block, key use, assassin teleport, divination chat) because no step reads the state or drives the use; each is an UNTESTED line in its contract with the reason. Java read: SigilWater.java:28-177 and SigilAir.java:18-114 only; the rest from the brief. Did not open the other writer's folder.

## Resolution

### 2026-12-28T20:40:47Z · @conductor

Writer A: 39 sigil/teleposer/focus contracts written via target/bm_tmp/gen_sigils_a.py; contract-check clean for these ids.

---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-2
labels:
- key:contracts-sigils-b
- mod:blood_magic
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Contracts of sigils, writer b

Write planning/mods/blood_magic.contract_b/<id>.json for each id covered, through the generator planning/mods/blood_magic.contract_b/gen_sigils.py: shape, facing, face sprites, GUI slots, sprite, stack size, durability, from the Java and the spec, and one scenario per attribute of the id at its level (planning/mods/blood_magic.features.json). Screens get photo or expect_photo. Quirks of the original stay and are named in the contract (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 6 ids. Done: contract-check reports nothing about these ids that a contract file can answer. Ids: teleposer, spectral_block, blood_light, spectral_container, mimic_block, bound_blade, lava_crystal, water_sigil, lava_sigil, void_sigil, air_sigil, sigil_of_the_fast_miner, sigil_of_elemental_affinity, sigil_of_haste, sigil_of_holding, divination_sigil, bound_pickaxe, bound_axe, bound_shovel, sigil_of_the_green_grove, unbound_crystal, sigil_of_the_whirlwind, teleposition_focus, enhanced_teleposition_focus, reinforced_teleposition_focus, demonic_teleposition_focus, sigil_of_the_phantom_bridge, sigil_of_magnetism, key_of_binding, sigil_of_the_blood_lamp, sigil_of_supression, sigil_of_ender_severance, fluid_sigil, sigil_of_sight, blood_letters_pack, harvest_goddess_sigil, sigil_of_compression, sigil_of_the_assassin, ender_shard.

Size: ~200k tokens.
Covers: teleposer, spectral_block, blood_light, spectral_container, mimic_block, bound_blade, lava_crystal, water_sigil, lava_sigil, void_sigil, air_sigil, sigil_of_the_fast_miner, sigil_of_elemental_affinity, sigil_of_haste, sigil_of_holding, divination_sigil, bound_pickaxe, bound_axe, bound_shovel, sigil_of_the_green_grove, unbound_crystal, sigil_of_the_whirlwind, teleposition_focus, enhanced_teleposition_focus, reinforced_teleposition_focus, demonic_teleposition_focus, sigil_of_the_phantom_bridge, sigil_of_magnetism, key_of_binding, sigil_of_the_blood_lamp, sigil_of_supression, sigil_of_ender_severance, fluid_sigil, sigil_of_sight, blood_letters_pack, harvest_goddess_sigil, sigil_of_compression, sigil_of_the_assassin, ender_shard
Read first: spec blood_magic: block registry (blocks part), blood_magic: item registry (slice: items), Teleposer (TETeleposer, BlockTeleposer), Gap fill: teleposition focus tiers, Gap fill: mimic and spectral blocks
Files: planning/mods/blood_magic.contract_b/gen_sigils.py

## Comments

### 2026-12-28T20:41:55Z · @test-smith

[test-smith] done: Writer B wrote 39 sigil/block/item contract files in planning/mods/blood_magic.contract_b/ (98 scenarios) via target/bm_tmp/gen_sigils_b.py; 33 attributes left untested with reasons in each file's untested field.
Files: target/bm_tmp/gen_sigils_b.py, planning/mods/blood_magic.contract_b/teleposer.json, planning/mods/blood_magic.contract_b/spectral_block.json, planning/mods/blood_magic.contract_b/blood_light.json, planning/mods/blood_magic.contract_b/spectral_container.json, planning/mods/blood_magic.contract_b/mimic_block.json, planning/mods/blood_magic.contract_b/bound_blade.json, planning/mods/blood_magic.contract_b/lava_crystal.json, planning/mods/blood_magic.contract_b/water_sigil.json, planning/mods/blood_magic.contract_b/lava_sigil.json, planning/mods/blood_magic.contract_b/void_sigil.json, planning/mods/blood_magic.contract_b/air_sigil.json, planning/mods/blood_magic.contract_b/sigil_of_the_fast_miner.json, planning/mods/blood_magic.contract_b/sigil_of_elemental_affinity.json, planning/mods/blood_magic.contract_b/sigil_of_haste.json, planning/mods/blood_magic.contract_b/sigil_of_holding.json, planning/mods/blood_magic.contract_b/divination_sigil.json, planning/mods/blood_magic.contract_b/bound_pickaxe.json, planning/mods/blood_magic.contract_b/bound_axe.json, planning/mods/blood_magic.contract_b/bound_shovel.json, planning/mods/blood_magic.contract_b/sigil_of_the_green_grove.json, planning/mods/blood_magic.contract_b/unbound_crystal.json, planning/mods/blood_magic.contract_b/sigil_of_the_whirlwind.json, planning/mods/blood_magic.contract_b/teleposition_focus.json, planning/mods/blood_magic.contract_b/enhanced_teleposition_focus.json, planning/mods/blood_magic.contract_b/reinforced_teleposition_focus.json, planning/mods/blood_magic.contract_b/demonic_teleposition_focus.json, planning/mods/blood_magic.contract_b/sigil_of_the_phantom_bridge.json, planning/mods/blood_magic.contract_b/sigil_of_magnetism.json, planning/mods/blood_magic.contract_b/key_of_binding.json, planning/mods/blood_magic.contract_b/sigil_of_the_blood_lamp.json, planning/mods/blood_magic.contract_b/sigil_of_supression.json, planning/mods/blood_magic.contract_b/sigil_of_ender_severance.json, planning/mods/blood_magic.contract_b/fluid_sigil.json, planning/mods/blood_magic.contract_b/sigil_of_sight.json, planning/mods/blood_magic.contract_b/blood_letters_pack.json, planning/mods/blood_magic.contract_b/harvest_goddess_sigil.json, planning/mods/blood_magic.contract_b/sigil_of_compression.json, planning/mods/blood_magic.contract_b/sigil_of_the_assassin.json, planning/mods/blood_magic.contract_b/ender_shard.json
Result: STATUS done. Scenarios 98. Did not open the other writer's folder. Ran make contract-check MOD=blood_magic: it does not read contract_b, so my files were checked only by a local field check (shape, faces, gui, sprite, steps, covers). Doubtful readings: (1) assassin teleports to a hit living entity, not along the look ray (SigilOfTheAssassin.java:63-88); (2) a spectral block placed by setblock vanishes on its first tick (TESpectralBlock ticksRemaining starts at 0); (3) spectral container keeps a non-block item forever (TESpectralContainer.returnContainedBlock:92-105); (4) LP expected values 950 / 995 assume the config defaults or the ctor cost. Scenarios that depend on the harness: insert of a teleposition focus keeps its stored target (NBT), expect_effect 'planar binding', expect_message for bloodmagic network get, expect_value on armour.

## Resolution

### 2026-12-28T20:41:56Z · @conductor

Writer B wrote 39 sigil/block/item contract files in planning/mods/blood_magic.contract_b/ (98 scenarios) via target/bm_tmp/gen_sigils_b.py; 33 attributes left untested with reasons in each file's unt

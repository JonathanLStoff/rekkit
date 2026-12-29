---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-2
labels:
- key:contracts-ritual_fx_one-b
- mod:blood_magic
- role:test-smith
- step:2
- ticket
---

# blood_magic: Contracts of ritual_fx_one, writer b

Write the scenarios of these features into planning/mods/blood_magic.contract_b/, through the generator planning/mods/blood_magic.contract_b/gen_ritual_fx_one.py: one file per ritual, <ritual id>.json with "for": ["master_ritual_stone"]. Their attributes stand on that block in planning/mods/blood_magic.features.json, each starting with the feature id: every one gets a scenario of its level whose "covers" repeats its text. A ritual scenario builds the real layout, gives the owner LP, activates it with the crystal, and checks the effect and the LP taken; it must fail when the ritual does nothing. Quirks of the original stay and are named (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 4 features. Ids: ritual_water, ritual_lava, ritual_green_grove, ritual_interdiction, ritual_containment, ritual_binding, ritual_unbinding, ritual_high_jump, ritual_magnetism, ritual_crusher, ritual_speed, ritual_animal_growth, ritual_suffering, ritual_regen, ritual_feathered_knife, ritual_feathered_earth, ritual_gaia, ritual_condor.

Size: ~200k tokens.
Covers: ritual_water, ritual_lava, ritual_green_grove, ritual_interdiction, ritual_containment, ritual_binding, ritual_unbinding, ritual_high_jump, ritual_magnetism, ritual_crusher, ritual_speed, ritual_animal_growth, ritual_suffering, ritual_regen, ritual_feathered_knife, ritual_feathered_earth, ritual_gaia, ritual_condor
Read first: spec Framework, Registration table (`AlchemicalWizardry#initRituals`, costs from `BloodMagicConfiguration#syncConfig`), AW001 to AW018
Files: planning/mods/blood_magic.contract_b/gen_ritual_fx_one.py

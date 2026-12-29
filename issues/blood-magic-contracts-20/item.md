---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-2
labels:
- key:contracts-ritual_fx_two-b
- mod:blood_magic
- role:test-smith
- step:2
- ticket
---

# blood_magic: Contracts of ritual_fx_two, writer b

Write the scenarios of these features into planning/mods/blood_magic.contract_b/, through the generator planning/mods/blood_magic.contract_b/gen_ritual_fx_two.py: one file per ritual, <ritual id>.json with "for": ["master_ritual_stone"]. Their attributes stand on that block in planning/mods/blood_magic.features.json, each starting with the feature id: every one gets a scenario of its level whose "covers" repeats its text. A ritual scenario builds the real layout, gives the owner LP, activates it with the crystal, and checks the effect and the LP taken; it must fail when the ritual does nothing. Quirks of the original stay and are named (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 4 features. Ids: ritual_falling_tower, ritual_ballad_of_alchemy, ritual_expulsion, ritual_supression, ritual_zephyr, ritual_harvest, ritual_conduit, ritual_ellipsoid, ritual_evaporation, ritual_spawn_ward, ritual_veil_of_evil, ritual_full_stomach, ritual_convocation, ritual_symmetry, ritual_stalling, ritual_crafting, ritual_phantom_hands, ritual_sphere_island.

Size: ~200k tokens.
Covers: ritual_falling_tower, ritual_ballad_of_alchemy, ritual_expulsion, ritual_supression, ritual_zephyr, ritual_harvest, ritual_conduit, ritual_ellipsoid, ritual_evaporation, ritual_spawn_ward, ritual_veil_of_evil, ritual_full_stomach, ritual_convocation, ritual_symmetry, ritual_stalling, ritual_crafting, ritual_phantom_hands, ritual_sphere_island
Read first: spec Framework, Blood Magic rituals AW019-AW036 (slice b)
Files: planning/mods/blood_magic.contract_b/gen_ritual_fx_two.py

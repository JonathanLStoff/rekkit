---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# scripts/pack_mod.py: accept attribute_modifiers (and sort_order) in mob_effect files

Horizon's MobEffect content struct takes both, but validate_mob_effect_json refuses attribute_modifiers as unknown. Then add to blood_magic mob_effect/boost.json: attribute minecraft:step_height, id blood_magic:boost_step, amount 0.4, operation add_value. It scales with the level: 1.0 at level 0, 1.4 with the haste sigil, over fences from level 2; the original is a flat 1.0.

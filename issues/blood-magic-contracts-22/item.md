---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-2
labels:
- key:contracts-spell_fx-b
- mod:blood_magic
- role:test-smith
- step:2
- ticket
---

# blood_magic: Contracts of spell_fx, writer b

Write the scenarios of these features into planning/mods/blood_magic.contract_b/, through the generator planning/mods/blood_magic.contract_b/gen_spell_fx.py: spell_<name>.json for each simple spell ("for": ["spell_table"]) and spell_fx_<element>.json for the four elements ("for": the paradigm block that casts it). The Earth and Fire projectile and self bodies of the spec have no attribute yet: add those to your scenarios too. Their attributes stand on that block in planning/mods/blood_magic.features.json, each starting with the feature id: every one gets a scenario of its level whose "covers" repeats its text. A ritual scenario builds the real layout, gives the owner LP, activates it with the crystal, and checks the effect and the LP taken; it must fail when the ritual does nothing. Quirks of the original stay and are named (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 4 features. Ids: spell_earth_bender, spell_explosions, spell_fire_burst, spell_frozen_water, spell_holy_blast, spell_lightning_bolt, spell_teleport, spell_watery_grave, spell_wind_gust, spell_effect_table.

Size: ~200k tokens.
Covers: spell_earth_bender, spell_explosions, spell_fire_burst, spell_frozen_water, spell_holy_blast, spell_lightning_bolt, spell_teleport, spell_watery_grave, spell_wind_gust, spell_effect_table
Read first: spec Simple spells (common/spell/simple), Complex spells (common/spell/complex, api/spell), Element x modifier x paradigm effects: cost formula (cse getCostOfEffect), Impact bodies: Earth and Fire, projectile and self (impactEffects/earth, fire), Impact bodies: Ice (impactEffects/ice, all 16 read), Impact bodies: Wind (impactEffects/wind, 14 of 16 read; ProjectileDefensiveWind and ToolDefaultWind absent), Impact bodies: Earth and Fire melee (impactEffects/earth, fire; part 1)
Files: planning/mods/blood_magic.contract_b/gen_spell_fx.py

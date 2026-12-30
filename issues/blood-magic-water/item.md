---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:armour-omega-water-earth
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-omega', '@blood-magic-contracts-13', '@blood-magic-contracts-14']
---

# blood_magic: Water and earth omega armour (8 pieces)

Water and earth omega pieces (OmegaArmourWater, OmegaArmourEarth; paradigms OmegaParadigmWater, OmegaParadigmEarth) for the four slots each. Earth pieces are passive-sheathed. Each element's paradigm hook (empty-hand interact, HP bar depletion) follows its paradigm class. Done: make contract-check clean for the eight ids; the level 1 and 2 scenarios pass for each.

Size: ~170k tokens.
Covers: water_omega_helmet, water_omega_plate, water_omega_leggings, water_omega_boots, earth_omega_helmet, earth_omega_plate, earth_omega_leggings, earth_omega_boots
Read first: spec Omega armour (OmegaArmour, OmegaParadigm, OmegaRegistry, OmegaStructureHandler), blood_magic: item registry (slice: items)
Java: OmegaArmourWater, OmegaArmourEarth, OmegaParadigmWater, OmegaParadigmEarth
Files: mods/blood_magic/src/omega/elements.rs, mods/blood_magic/hooks/src/glue/omega.rs

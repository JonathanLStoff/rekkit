---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:armour-omega-wind-fire
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-water', '@blood-magic-contracts-13', '@blood-magic-contracts-14']
---

# blood_magic: Wind and fire omega armour (8 pieces)

Wind and fire omega pieces (OmegaArmourWind, OmegaArmourFire; paradigms OmegaParadigmWind, OmegaParadigmFire) for the four slots each, with the passive-sheathed state. Same file as the water and earth ticket, so this one runs after it. Done: make contract-check clean for the eight ids; the level 1 and 2 scenarios pass for each.

Size: ~170k tokens.
Covers: wind_omega_helmet, wind_omega_plate, wind_omega_leggings, wind_omega_boots, fire_omega_helmet, fire_omega_plate, fire_omega_leggings, fire_omega_boots
Read first: spec Omega armour (OmegaArmour, OmegaParadigm, OmegaRegistry, OmegaStructureHandler), blood_magic: item registry (slice: items)
Java: OmegaArmourWind, OmegaArmourFire, OmegaParadigmWind, OmegaParadigmFire
Files: mods/blood_magic/src/omega/elements.rs, mods/blood_magic/hooks/src/glue/omega.rs

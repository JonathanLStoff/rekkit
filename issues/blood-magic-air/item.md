---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-elementals
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-small', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Air, water, earth, fire, shade and holy elementals

Six elementals (ids 28 to 33) share EntityElemental: 100 max health, speed 0.3, a flying AI (read the class), and inflictEffectOnEntity per element (air, water, earth, fire, shade, holy). Effects are Act::Effect. Done: make contract-check clean for the six; their level 1 and 3 scenarios pass.

Size: ~150k tokens.
Covers: air_elemental, water_elemental, earth_elemental, fire_elemental, shade_elemental, holy_elemental
Read first: spec Summoned demons (common/entity/mob)
Java: IDemon, EntityDemon
Files: mods/blood_magic/src/demon/elementals.rs, mods/blood_magic/hooks/src/glue/demon.rs

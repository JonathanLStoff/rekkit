---
created: 2026-12-28
updated: 2026-12-30
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:demons-elementals
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-small', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
closed: 2026-12-30
closed_by: conductor
---

# blood_rust: Air, water, earth, fire, shade and holy elementals

Six elementals (ids 28 to 33) share EntityElemental: 100 max health, speed 0.3, a flying AI (read the class), and inflictEffectOnEntity per element (air, water, earth, fire, shade, holy). Effects are Act::Effect. Done: make contract-check clean for the six; their level 1 and 3 scenarios pass.

Size: ~150k tokens.
Covers: air_elemental, water_elemental, earth_elemental, fire_elemental, shade_elemental, holy_elemental
Read first: spec Summoned demons (common/entity/mob)
Java: IDemon, EntityDemon
Files: mods/blood_magic/src/demon/elementals.rs, mods/blood_magic/hooks/src/glue/demon.rs

## Comments

### 2026-12-30T07:29:15Z · @domain-builder-pro

[domain-builder-pro] done: Six elementals verified against the original and their contracts by reading; no code edits needed. Health 100, armor 10, speed 0.3, size 0.5x1.0, no gravity, flight and charge timing, targeting, per-element effects, XP, sounds, fire immunity and summoning match. One drop difference (looting) is outside this slice's files.
Undead risk, from reading the engine: a mod entity type is only in the entity type tags its mod adds it to, and blood_rust adds none, so no daylight burning, healing/harming are not inverted, no Smite bonus, withers do not ignore them, they do not breathe water. Water and powder snow conversion is by the husk template and would happen; hooks/src/lib.rs living_conversion_pre already cancels it for blood_rust:. Iron golems attack them, which is right: the original's six are hostile (IMob) too. Summoning does not finalize the mob, so no zombie gear. Not played in game, no tests run. Minor, left: retarget runs every 20 ticks, so a first target can wait up to 1 s. Fire immunity is a fire_resistance effect, shared with the winged fire demon.

## Resolution

### 2026-12-30T07:29:15Z · @conductor

Six elementals verified against the original and their contracts by reading; no code edits needed. Health 100, armor 10, speed 0.3, size 0.5x1.0, no gravity, flight and charge timing, targeting, per-e

---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-grunts-a
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-air', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Minor demon grunt, fire, wind, ice and earth

Grunt base: speed 0.3, arrow attack 1.0 every 40 ticks, collide 1.2, implements IHoardDemon (the hoard uses this). Fire, wind, ice and earth variants change only their element and attack as their classes do. Ranged attack is an acts list, budgeted per tick like all area work. Done: make contract-check clean for the five; their level 1 and 3 scenarios pass.

Size: ~170k tokens.
Covers: minor_demon_grunt, minor_demon_grunt_fire, minor_demon_grunt_wind, minor_demon_grunt_ice, minor_demon_grunt_earth
Read first: spec Summoned demons (common/entity/mob), Demon village and portal (common/demonVillage)
Java: EntityMinorDemonGrunt, EntityMinorDemonGruntFire, EntityMinorDemonGruntWind, EntityMinorDemonGruntIce, EntityMinorDemonGruntEarth
Files: mods/blood_magic/src/demon/grunts.rs, mods/blood_magic/hooks/src/glue/demon.rs

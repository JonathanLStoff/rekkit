---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-grunts-b
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-minor', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Guardian grunt and its four element variants

Guardian grunt and its wind, fire, ice and earth variants (ids 34 to 43 with the grunts above). Same grunts.rs as the previous ticket, so it runs after it. Constructors are not read in the spec; read each with java-show. Done: make contract-check clean for the five; their level 1 and 3 scenarios pass.

Size: ~170k tokens.
Covers: minor_demon_grunt_guardian, minor_demon_grunt_guardian_wind, minor_demon_grunt_guardian_fire, minor_demon_grunt_guardian_ice, minor_demon_grunt_guardian_earth
Read first: spec Summoned demons (common/entity/mob), Demon village and portal (common/demonVillage)
Java: EntityMinorDemonGruntGuardian, EntityMinorDemonGruntGuardianWind, EntityMinorDemonGruntGuardianFire, EntityMinorDemonGruntGuardianIce, EntityMinorDemonGruntGuardianEarth
Files: mods/blood_magic/src/demon/grunts.rs, mods/blood_magic/hooks/src/glue/demon.rs

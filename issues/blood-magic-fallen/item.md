---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-mobs-a
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-demon', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Fallen angel, lower guardian, bile demon, winged fire demon

Fallen Angel (id 20): speed 0.3, arrow attack 1.0 every 40 ticks, range 15. Lower Guardian (id 21): speed 0.3; its class is the one in the outline features, AI read with java-show. Bile Demon (id 22): speed 0.2, size 1.3 by 2.0, melee and follow. Winged Fire Demon (id 23): speed 0.3, 200 health untamed, melee 2, flight. Ranged shots are acts (Spawn of the projectile kind, not the projectile logic). Done: make contract-check clean for the four; their level 1, 3 and 4 scenarios pass.

Size: ~170k tokens.
Covers: fallen_angel, lower_guardian, bile_demon, winged_fire_demon
Read first: spec Summoned demons (common/entity/mob), Demon base (EntityDemon)
Java: FallenAngel, EntityBileDemon, EntityWingedFireDemon
Files: mods/blood_magic/src/demon/mobs_a.rs, mods/blood_magic/hooks/src/glue/demon.rs

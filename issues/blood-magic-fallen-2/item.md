---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: fallen_angel, winged_fire_demon, small_earth_golem, ice_demon never shoot

Java setCombatTask gives them only the arrow AI, range 15, projectile speed 1.8: angel HolyProjectile 5 every 40 ticks; winged fire FireProjectile 20 every 40; golem MudProjectile 3 (slowness amp 2, 100 ticks, not blindness) every 25; ice IceProjectile 3 every 30-50. Port: glue/demon.rs tick() returns for every kind but grunts and elementals before shoot(); shoot() also uses one INTERVAL 40, has no mud arm (falls to Holy), and stats.rs has the angel as Ranged::Unread. They can only melee as the zombie/vex template

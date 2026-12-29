---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-mobs-b
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-fallen', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Small earth golem, ice demon, boulder fist, shade

Small Earth Golem (id 24): speed 0.4, ranged, 10 health untamed, melee 2; its 0.2 by 1.0 size is read from the class. Ice Demon (id 25): speed 0.4, arrow attack every 30 to 50 ticks. Boulder Fist (id 26): speed 0.3, melee 1.2 and a ranged boulder. Shade (id 27): speed 0.3, melee, aggro on players through EntityAITargetAggro (cloaking variant). Done: make contract-check clean for the four; their level 1, 3 and 4 scenarios pass.

Size: ~170k tokens.
Covers: small_earth_golem, ice_demon, boulder_fist, shade
Read first: spec Summoned demons (common/entity/mob), Demon base (EntityDemon)
Java: EntityIceDemon, EntityAITargetAggro, EntityAITargetAggroCloaking
Files: mods/blood_magic/src/demon/mobs_b.rs, mods/blood_magic/hooks/src/glue/demon.rs

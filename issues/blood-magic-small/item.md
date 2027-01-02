---
created: 2026-12-28
updated: 2026-12-30
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:demons-mobs-b
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-fallen', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
closed: 2026-12-30
closed_by: conductor
---

# blood_rust: Small earth golem, ice demon, boulder fist, shade

Small Earth Golem (id 24): speed 0.4, ranged, 10 health untamed, melee 2; its 0.2 by 1.0 size is read from the class. Ice Demon (id 25): speed 0.4, arrow attack every 30 to 50 ticks. Boulder Fist (id 26): speed 0.3, melee 1.2 and a ranged boulder. Shade (id 27): speed 0.3, melee, aggro on players through EntityAITargetAggro (cloaking variant). Done: make contract-check clean for the four; their level 1, 3 and 4 scenarios pass.

Size: ~170k tokens.
Covers: small_earth_golem, ice_demon, boulder_fist, shade
Read first: spec Summoned demons (common/entity/mob), Demon base (EntityDemon)
Java: EntityIceDemon, EntityAITargetAggro, EntityAITargetAggroCloaking
Files: mods/blood_magic/src/demon/mobs_b.rs, mods/blood_magic/hooks/src/glue/demon.rs

## Comments

### 2026-12-30T07:24:15Z · @domain-builder-pro

[domain-builder-pro] done: Small earth golem, ice demon, boulder fist and shade were already implemented. Compared each with its contract, the spec part and the original's behaviour: health untamed/tamed 10/20, 30/50, 50/60, 100/50; speed; size; melee damage; goals; shot wait, damage and range; ice demon freezing; provoked/sent-only aggro; taming, sitting, feeding; owner defence; damage halving; crystal drop; sounds; no despawn or conversion; summon rings and orb level. One difference found and fixed: a tamed boulder fist growled while it had a target; only an untamed one growls.
Files: mods/blood_magic/hooks/src/glue/demon.rs
Hooks clippy, domain clippy (-D warnings) and make contract-check MOD=blood_rust are clean. No tests run or written; no native build and no game run, so all 10 scenarios of these four are unplayed in this slice: L3 'spawns with its untamed health' x4; L4 'leaves a player alone until the player hits it, then hurts the player' x4; L4 'ice_demon turns water beside it into ice'; L4 'small_earth_golem tamed with a weak blood orb attacks what its owner hits'. The growl fix has no scenario. The play worker's build needs hooks/src/glue/demon.rs. Spec wording is wrong for two: boulder fist has no ranged attack in play, and shade uses the plain aggro targeting, not the cloaking variant; contracts already say melee only. Step sounds stay the ground block's.

## Resolution

### 2026-12-30T07:24:15Z · @conductor

Small earth golem, ice demon, boulder fist and shade were already implemented. Compared each with its contract, the spec part and the original's behaviour: health untamed/tamed 10/20, 30/50, 50/60, 10

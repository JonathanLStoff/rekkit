---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: LivingFlyingSpeedEvent does not say whether the player is flying

It fires for creative flight too (motion/ladder.rs:114-131), and neither the event nor LivingEntityView has a flying flag. The mod notes PlayerRef::abilities each tick instead, which can be one tick late when flight starts or stops.

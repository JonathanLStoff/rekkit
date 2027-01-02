---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: baby angry zombies burn, and may drop gear and experience

In 1.4.7 a child zombie does not burn by day and leaves no equipment or experience (from knowledge of 1.4.7, not in the decompiled folder). Horizon's burn_undead (ai.rs:3440) has no baby exception, and the loot tables do not cover gear or experience. Low priority: the mod's own spawns are never babies (zombies.rs:216).

## Resolution

### 2026-12-28T21:37:47Z · @conductor

Scenario taken over, or in tc3-mob-harm.

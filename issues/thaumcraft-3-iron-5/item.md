---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: iron_golem_guardian_entity contract summons husks without setting a difficulty

planning/harness.md says each scenario starts on peaceful, where hostile mobs are removed. planning/mods/thaumrust_3.contract/iron_golem_guardian_entity.json has no difficulty step in its target, dart and Visor scenarios, so its husks and creepers may vanish and the health checks fail. Other contracts of the mod (angry_zombie, firebat, wisp) set one, and the three new files do. Not confirmed in the game.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-living.

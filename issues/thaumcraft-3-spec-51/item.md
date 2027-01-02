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

# thaumrust_3 spec: golem base health is not 10 for every worker

The 'Golem base entity' section says 'Health 10'. The Java gives clay and stone golems (plain and advanced) 15 (EntityGolemClay#aT:192-194, EntityGolemStone#aT:46-48) and the straw golem 8 (EntityGolemStraw#aT:51-53). The contracts' notes already say so and the code follows them; only planning/mods/thaumrust_3.md needs the correction.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-living.

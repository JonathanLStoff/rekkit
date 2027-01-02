---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: golems raise their arms when they strike, harvest and shoot

render::start exists but nobody calls it for these, so the arms stay in the walking pose. Add `render::start(host, entity, Motion::Act)` in golems/guard.rs strike (beside own.swing; AIAttackOnCollide.java:65 startActionTimer) and in golems/harvest.rs after a successful harvest (its caller harvest_nearby has the entity; AIHarvestCrop.java:172), and `Motion::LeftArm` in golems/darts.rs shoot (beside own.swing; EntityGolemBase#startLeftArmTimer). These files belong to other tickets.

## Resolution

### 2026-12-28T19:27:09Z · @conductor

Now part of tc3-golem-loose-2.

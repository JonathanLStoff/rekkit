---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: golems raise their arms when they strike, harvest and shoot

Call render::start(host, entity, Motion::Act) in golems/guard.rs beside the main-hand swing (AIAttackOnCollide:65) and in golems/harvest.rs at a harvest (AIHarvestCrop:172), and Motion::LeftArm in golems/darts.rs beside the off-hand swing. Those files belong to other tickets. The renderer does not see the engine's own swing.

## Resolution

### 2026-12-28T19:27:09Z · @conductor

Now part of tc3-golem-loose-2.

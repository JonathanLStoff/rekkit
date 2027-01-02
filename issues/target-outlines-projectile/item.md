---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# target: the outline's 'projectile prediction each tick' has no arrow effect in the Java

predictOtherProjectiles raytraces only classes in EXTRA_PROJECTILE_CLASSES (FlansMod EntityBullet, loaded only if that mod is present). Arrows are scored only by collision. The port should not claim arrow prediction; no scenario tests it.

## Resolution

### 2026-12-30T00:42:36Z · @conductor

Same finding as openblocks-target-second-2: only Flan's Mod's bullet. Decision 10.

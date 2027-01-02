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

# spec: isAboveTarget has no canMagnetPickEntities check

planning/mods/openblocks.md (the crane spec section, 'isAboveTarget') says it is true only when Config.canMagnetPickEntities is true. The Java (EntityMagnet.java line 94, func_70071_h_) sets this.isAboveTarget = !this.detectEntityTargets().isEmpty() with no config check. The port should follow the Java (or the user should decide the case); the spec sentence is wrong.

## Resolution

### 2026-12-30T02:01:21Z · @conductor

The outline is right: line 94 only sets the field; the method everyone asks, EntityMagnet.isAboveTarget() (line 235-236), returns the field && Config.canMagnetPickEntities.

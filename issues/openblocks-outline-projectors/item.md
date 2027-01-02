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

# openblocks outline: the projector's light does not depend on litWhenDisplayingMap

BlockProjector.java lines 31-33 (getLightValue) return clamp(Config.projectorLightLevelValue, 0, 15) when meta bit 0 is set, else 0. The method reads no litWhenDisplayingMap setting. The outline attribute 'light 10 (projectorLightLevelValue) when active and litWhenDisplayingMap is on; 0 otherwise (the setting off means no light even when active)' and the spec's note on that correction are wrong on that clause. The contract follows the Java: light is the projectorLightLevelValue (default 10) when active, 0 otherwise.

## Resolution

### 2026-12-30T02:04:12Z · @conductor

Known and decided: the original never reads the setting, the port gives it its comment's meaning; with the default the light is the original's (outline, maps, conductor's answers).

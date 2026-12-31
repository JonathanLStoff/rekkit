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

# openblocks projector outline: light is not gated by litWhenDisplayingMap

The outline attribute says the light is 10 'when active and litWhenDisplayingMap is on; 0 otherwise (the setting off means no light even when active)'. The Java does not read that setting: BlockProjector.java:32 is getLightValue = active bit ? clamp(Config.projectorLightLevelValue, 0, 15) : 0, and Config.java:289 declares litWhenDisplayingMap = true with no other use in the decompiled source (java-find finds only the declaration). The attribute should read: light = projectorLightLevelValue (default 10, clamped 0 to 15) when the active bit is set, 0 otherwise; the setting does nothing in the original.

## Resolution

### 2026-12-30T01:54:26Z · @conductor

Known and decided (outline, maps, conductor's answers): the original never reads litWhenDisplayingMap; the port gives it its comment's meaning. With the default (on) the light is the original's. The open question in the outline now points to that answer.

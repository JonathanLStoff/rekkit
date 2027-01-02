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

# openblocks outline: canvas 'a layer with an unknown or missing stencil name is skipped on load' is presented as classic, but the Java crashes

SyncableBlockLayers.Layer.createFromNBT:247 calls Stencil.valueOf on the saved name, which throws on an unknown or missing name, so the chunk does not load. The skip is a port fix under policy 1 (crash), and the attribute should say so.

## Resolution

### 2026-12-30T02:09:39Z · @conductor

The attribute now says that the skip is a port fix and that the original crashes.

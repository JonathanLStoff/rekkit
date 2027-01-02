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

# openblocks outline: canvas 'layers per side capped at 127' is presented as a classic rule, but the Java has no cap

TileEntityCanvas.applyPaint:115-138, useStencil:173-193 and SyncableBlockLayers.pushNewStencil:110-116 add layers with no limit. The only limit is SyncableBlockLayers.writeToStream:27 (writeByte of the layer count: 128 becomes -128, a desync). The attribute should say it is a port fix under policy 1 (desync), not a classic rule.

## Resolution

### 2026-12-30T02:09:39Z · @conductor

The attribute now says that the cap of 127 is a port fix; the original has none and breaks at 128.

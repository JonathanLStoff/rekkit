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

# elevator_rotating outline: attribute 'recolourBlock on the server sets the colour and syncs' cannot be reached by any player action

The only recolourBlock bodies are BlockElevator.java:33 and BlockElevatorRotating.java:42; ItemPaintBrush.java:109 calls recolourBlockRGB on canvases only. The attribute needs a fake caller; reword it as the dye click (TileEntityElevatorRotating.java:60-77) or drop it.

## Resolution

### 2026-12-30T01:35:05Z · @conductor

Attribute dropped: nothing in the original calls recolourBlock; the dye click has its own attribute.

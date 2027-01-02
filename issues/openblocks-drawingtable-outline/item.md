---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks drawingtable outline: the arrow buttons are 20 x 20, not 16 x 16

GuiComponentIconButton makes the button 4 wider and higher than its 16 x 16 icon, so the arrows are 20 x 20 in the Java; the outline and the contract's text say 16 x 16. The port follows the Java; clicks of the scenarios still hit.

## Resolution

### 2026-12-30T15:28:13Z · @conductor

Outline corrected: 20 x 20 around a 16 x 16 icon.

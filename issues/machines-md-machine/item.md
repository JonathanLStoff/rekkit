---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-5-extract
closed: 2026-12-29
closed_by: conductor
---

# machines.md: machine GUI backgrounds

machines.md says the four machine screens use the jar's own GUI textures, but the jar has only textures/gui/bookimage.png and textures/gui/projector.png; the outline needs another source or the stock background.

## Resolution

### 2026-12-30T00:55:50Z · @conductor

The screens draw OpenModsLib's components.png panel (BaseComponent line 23, GuiComponentPanel). Outline corrected; see "Screens" in openblocks.groups.md.

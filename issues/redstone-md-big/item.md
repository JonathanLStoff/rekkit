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

# redstone.md: big button screen texture

redstone.md names the big button's screen texture openblocks.gui.bigbutton, which is not a file in the jar; the map carries models/bigbutton.png and blocks/bigbutton.png instead. The outline must say which one the screen uses.

## Resolution

### 2026-12-30T00:55:50Z · @conductor

openblocks.gui.bigbutton is the title's lang key (GuiBigButton line 8), not a texture. Outline corrected; see "Screens" in openblocks.groups.md.

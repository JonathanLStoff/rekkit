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

# guide.md line 54: the change_box_size chat line has minus signs on the negative sides

TileEntityGuide.notifyPlayer (TileEntityGuide.java:373-381) passes -negX, -negY, -negZ, posX, posY, posZ. The outline says 'with the six values (negX .. posZ)', which reads as the raw values; the message 'Changing size to (-8,-3,-8):(8,3,8)' needs the minus.

## Resolution

### 2026-12-30T02:20:54Z · @conductor

Corrected in 7e83d170 (TileEntityGuide.java 373-381).

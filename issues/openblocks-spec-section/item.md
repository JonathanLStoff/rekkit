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

# openblocks spec section 'imaginary' (spec markers 2571-2572) is empty

The block's spec section has no text, so the block's shape, states and view can only come from the outline and the Java; the imaginary block needs its states written out in the spec (BlockImaginary, TileEntityImaginary.CollisionType, ItemImaginary.PlacementMode).

## Resolution

### 2026-12-30T01:05:05Z · @conductor

Not a mistake: lines 2571-2572 are only the group heading; the text follows directly under "Imaginary (part: imaginary)" (2573-2819) and spec-show prints it.

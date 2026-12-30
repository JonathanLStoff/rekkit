---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# magic_mirror: plain sprite 112 texture, with 113/114 as separate overlays

contract-check wants ss_core.png#112 on all six faces, but textures/block/magic_mirror.png is 112 with 113 baked in, so all six fail (asset-smith). Once plain 112 and an overlay exist, the block model needs 112 on the pane and the overlay on its front (down) face only; now the frame is also on the back and edges.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-models-a.

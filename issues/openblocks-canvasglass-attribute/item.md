---
created: 2026-12-30
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-31
closed_by: conductor
---

# openblocks: canvasglass attribute 'hidden from the creative tab and from NEI' has no scenario

contract-check names it. No step can read the creative tab; the fact is kept: openblocks:canvasglass is not in the tab's list.

## Resolution

### 2026-12-31T14:26:10Z · @conductor

Done: openblocks.proofs.json proves it by the unit test it_leaves_out_only_the_glass_canvas_and_the_height_map; contract-check is clean.

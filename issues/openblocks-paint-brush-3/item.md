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

# openblocks paint_brush: duplicate with rustpower_2 (decide shared_with or not_shared)

make contract-check reports rustpower_2 already ports paint_brush. Decide whether the item is shared (shared_with) or differs (not_shared with the reason); the contract is not edited for this.

## Resolution

### 2026-12-30T01:45:27Z · @conductor

Not shared: this brush holds any RGB colour, paints canvases and vanilla colour blocks and wears out to plain; the settling reader writes that as not_shared in both files.

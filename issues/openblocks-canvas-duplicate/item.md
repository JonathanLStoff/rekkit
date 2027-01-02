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

# openblocks canvas: duplicate with rustpower_2 (decide shared_with or not_shared)

make contract-check reports rustpower_2 already ports canvas. Decide whether the block is shared (shared_with) or differs (not_shared with the reason). Same decision as paint_brush.

## Resolution

### 2026-12-30T01:46:01Z · @conductor

Not shared: a hidden-block canvas that takes stencil layers per side, nothing like Rust's sign canvas; the settling reader writes not_shared in both files.

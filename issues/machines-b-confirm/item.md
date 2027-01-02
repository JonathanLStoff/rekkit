---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# machines_b: confirm moistener product placement slot range in InventoryUtil.tryAddStack call

tryAddPending passes (this, product, 10, 1, true); the target slot range is not read.

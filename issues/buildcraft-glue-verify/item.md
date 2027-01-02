---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust glue: verify the lava block ids amq.G and amq.F in BlockUtil.canChangeBlock

The Cell::Unchangeable mapping for lava assumes those two ids; confirm them against the decompiled block table.

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: amq.F and amq.G are flowing and still lava (10, 11), by the block table's order.

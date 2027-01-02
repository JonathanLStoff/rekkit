---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: open-blocks
---

# Creative tab order: check ModStartupHelper registration order

The port keeps declaration order (blocks, then items); whether the original's helper uses reflection order was not checked.

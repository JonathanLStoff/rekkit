---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
---

# explosion approximated: Java world.func_72876_a at radius 4r is not reproduced

Only the sphere is cleared (breakable, not fluid, no drops) before placement; the Java explosion also breaks blocks outside the sphere. Block meta of focus and ore stacks is ignored.

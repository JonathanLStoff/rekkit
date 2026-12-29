---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# Recipe managers: sets are HashSet order, so the first match is undefined

where two recipes match, the Java picks by set iteration order; the port needs a fixed order.

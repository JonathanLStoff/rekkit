---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# Carpenter: check output room before consuming inputs in workCycle

workCycle ignores the return of tryAddStack, so a product can be lost when slot 10 fills between hasWork and workCycle.

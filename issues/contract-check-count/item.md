---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# contract-check: count a block placed by an earlier `use` on the floor as placed

arcane_door and the warded stones place their block with {use, on: [x,-1,z]} and then click it; the checker calls that clicking air and reports a placeholder.

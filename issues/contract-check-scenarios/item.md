---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# contract-check: scenarios that place blocks another way are called placeholders

It says of the arcane_door scenarios of the second test writer (and of the warded stones', 74 lines for the mod) that they right-click where 'no step placed a block'. issues/tc3-contract-fixes-2 already notes the jump from 14 to 74. Either the check misses a way of placing or the scenarios need a setblock step: for the test-smith or the tooling.

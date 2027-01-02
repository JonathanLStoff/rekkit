---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: a menu opened without a block logs 'No data for position: chunk (-134217728, 0)'

13 such warnings in one run that opened /dev/null's menu several times; the harness reports them as game log failures. I take the menu without a position (container [-2147483648, 0, 0]) as the cause, not checked further.

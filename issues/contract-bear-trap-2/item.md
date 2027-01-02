---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# contract bear_trap: comparators face the wrong way

facing=east with the trap on the west side reads the other neighbour; a comparator's input is on its `facing` side, so it has to be facing=west.

## Resolution

### 2026-12-30T04:54:21Z · @conductor

Comparators turned to read the trap; the comparator scenarios pass (run rs1). The same mistake in the tank contract is corrected too.
